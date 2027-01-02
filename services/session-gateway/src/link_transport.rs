use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::auth_context::RealtimeAuthContextResolver;
use axum::http::{HeaderMap, HeaderValue, header};
use im_app_context::{AppContext, AppContextError};
use sdkwork_im_ccp_binding_udp::{CCP_UDP_MAX_DATAGRAM_BYTES, UdpBinding};
use sdkwork_im_ccp_codec_json::JsonEnvelopeCodec;
use sdkwork_im_ccp_control::{AuthBindFrame, AuthOkFrame, ControlFrame, ErrorFrame};
use sdkwork_im_ccp_core::{CcpEnvelope, CcpRoute, ProtocolVersion, TransportBinding};
use sdkwork_im_data_transfer::error::DataTransferError;
use sdkwork_im_data_transfer::wire::{
    CCP_DATA_ERROR_SCHEMA, CCP_DATA_FRAGMENT_SCHEMA, DataErrorPayload, build_fragment_view,
};
use sdkwork_im_data_transfer::{DataLinkRegistration, DataTransferRuntime};
use sdkwork_im_runtime_link::{
    LinkConnectionKey, LinkConnectionRecord, LinkConnectionRegistry, LinkHelloError, LinkSession,
    LinkShardDispatcher, LinkTransportKind, OutboundQueuePolicy,
};
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::sync::Semaphore;
use tokio::task::JoinHandle;
use tracing::{info, warn};

use crate::client_route_registration::ClientRouteRegistration;
use crate::client_route_state::ClientRouteState;
use crate::cluster_route_event_auth::validate_link_bind_addr_for_cleartext_tokens;
use crate::data_transfer_protocol::{
    UDP_PULL_WINDOW_BYTE_BUDGET, data_caller_from_auth, data_error_payload,
    execute_stream_data_command_with_budget,
};
use crate::link_business_contract::{
    LinkClientBusinessFrame, validate_link_client_business_envelope,
};
use crate::link_framing::{
    read_framed_envelope, send_framed_control_frame, send_framed_error_and_close,
};
use crate::link_quic::{resolve_quic_bind_addr, spawn_quic_listener};
use crate::link_realtime::{RealtimeFramedSessionInput, serve_realtime_framed_session};
use crate::trace_identity::new_server_trace_id;
use crate::{ApiError, RealtimePlaneAssembly};

const REALTIME_TCP_BIND_ENV: &str = "SDKWORK_IM_REALTIME_TCP_BIND_ADDR";
const REALTIME_UDP_BIND_ENV: &str = "SDKWORK_IM_REALTIME_UDP_BIND_ADDR";
const REALTIME_UDP_DATA_SESSION_TTL_SECS_ENV: &str =
    "SDKWORK_IM_REALTIME_UDP_DATA_SESSION_TTL_SECS";
const REALTIME_UDP_DATA_SESSION_TTL_DEFAULT_SECS: u32 = 300;
const REALTIME_MAX_LINK_CONNECTIONS_ENV: &str = "SDKWORK_IM_REALTIME_MAX_LINK_CONNECTIONS";
const REALTIME_MAX_LINK_CONNECTIONS_DEFAULT: usize = 10_000;
const REALTIME_HANDSHAKE_TIMEOUT_SECS_ENV: &str = "SDKWORK_IM_REALTIME_HANDSHAKE_TIMEOUT_SECS";
const REALTIME_HANDSHAKE_TIMEOUT_DEFAULT_SECS: u64 = 15;

pub(crate) fn resolve_handshake_timeout() -> Duration {
    let secs = std::env::var(REALTIME_HANDSHAKE_TIMEOUT_SECS_ENV)
        .ok()
        .and_then(|raw| raw.parse::<u64>().ok())
        .unwrap_or(REALTIME_HANDSHAKE_TIMEOUT_DEFAULT_SECS)
        .max(1);
    Duration::from_secs(secs)
}

struct StreamLinkAuthResult {
    context: AppContext,
    device_id: String,
    resume_after_seq: Option<u64>,
}

#[derive(Clone)]
struct UdpDataPeer {
    token: String,
    caller: sdkwork_im_data_transfer::DataCaller,
    device_id: String,
    peer_addr: Arc<Mutex<SocketAddr>>,
    expires_at: Arc<Mutex<Instant>>,
    link: DataLinkRegistration,
}

#[derive(Clone)]
pub struct LinkTransportRuntime {
    assembly: RealtimePlaneAssembly,
    node_id: String,
    connection_registry: Arc<LinkConnectionRegistry>,
    shard_dispatcher: LinkShardDispatcher,
    connection_semaphore: Arc<Semaphore>,
    route_registration: ClientRouteRegistration,
    auth_resolver: RealtimeAuthContextResolver,
    udp_data_peers: Arc<Mutex<HashMap<String, UdpDataPeer>>>,
}

impl LinkTransportRuntime {
    pub fn new(
        assembly: RealtimePlaneAssembly,
        node_id: impl Into<String>,
        auth_resolver: RealtimeAuthContextResolver,
    ) -> Self {
        let node_id = node_id.into();
        let client_route_state = ClientRouteState::default();
        let route_registration = ClientRouteRegistration::new(
            node_id.clone(),
            assembly.realtime_cluster(),
            assembly.presence_runtime(),
            assembly.realtime_runtime(),
            client_route_state,
        );
        Self {
            assembly,
            node_id,
            connection_registry: Arc::new(LinkConnectionRegistry::new()),
            shard_dispatcher: LinkShardDispatcher::default_realtime(),
            connection_semaphore: Arc::new(Semaphore::new(resolve_max_link_connections())),
            route_registration,
            auth_resolver,
            udp_data_peers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub(crate) fn node_id(&self) -> &str {
        self.node_id.as_str()
    }

    pub(crate) fn connection_semaphore(&self) -> Arc<Semaphore> {
        self.connection_semaphore.clone()
    }

    pub(crate) async fn serve_quic_connection(
        &self,
        connection: quinn::Connection,
    ) -> Result<(), String> {
        let peer_addr = connection.remote_address();
        let (mut send, mut recv) = connection
            .accept_bi()
            .await
            .map_err(|error| format!("quic bi stream accept failed: {error}"))?;
        let auth = self
            .complete_stream_link_handshake(
                &mut recv,
                &mut send,
                TransportBinding::Quic1,
                LinkTransportKind::Quic,
                peer_addr,
            )
            .await?;
        info!(
            target: "sdkwork.im",
            event = "im.link.quic.authenticated",
            peer = %peer_addr,
            node_id = %self.node_id,
            "quic link session entering realtime loop"
        );
        serve_realtime_framed_session(
            recv,
            send,
            RealtimeFramedSessionInput {
                transport: TransportBinding::Quic1,
                auth: auth.context,
                device_id: auth.device_id,
                resume_after_seq: auth.resume_after_seq,
                runtime: self.assembly.realtime_runtime(),
                data_transfer: self.assembly.data_transfer_runtime(),
                route_owner: self.route_registration.clone(),
            },
        )
        .await
    }

    #[cfg(test)]
    pub(crate) fn assembly(&self) -> &RealtimePlaneAssembly {
        &self.assembly
    }

    pub fn spawn_listeners(&self) -> Vec<JoinHandle<()>> {
        let mut handles = Vec::new();
        if let Some(bind_addr) = resolve_optional_bind_addr(REALTIME_TCP_BIND_ENV) {
            if let Err(error) = validate_link_bind_addr_for_cleartext_tokens("tcp", bind_addr) {
                warn!(target: "sdkwork.im", event = "im.link.tcp.bind_rejected", %error);
            } else {
                let runtime = self.clone();
                handles.push(tokio::spawn(async move {
                    if let Err(error) = runtime.serve_tcp_listener(bind_addr).await {
                        warn!(target: "sdkwork.im", event = "im.link.tcp.failed", %error);
                    }
                }));
            }
        }
        if let Some(bind_addr) = resolve_optional_bind_addr(REALTIME_UDP_BIND_ENV) {
            if let Err(error) = validate_link_bind_addr_for_cleartext_tokens("udp", bind_addr) {
                warn!(target: "sdkwork.im", event = "im.link.udp.bind_rejected", %error);
            } else {
                let runtime = self.clone();
                handles.push(tokio::spawn(async move {
                    if let Err(error) = runtime.serve_udp_listener(bind_addr).await {
                        warn!(target: "sdkwork.im", event = "im.link.udp.failed", %error);
                    }
                }));
            }
        }
        if let Some(bind_addr) = resolve_quic_bind_addr() {
            handles.push(spawn_quic_listener(self.clone(), bind_addr));
        }
        handles
    }

    async fn serve_tcp_listener(&self, bind_addr: SocketAddr) -> Result<(), String> {
        let listener = TcpListener::bind(bind_addr)
            .await
            .map_err(|error| format!("tcp link listener failed to bind {bind_addr}: {error}"))?;
        info!(
            target: "sdkwork.im",
            event = "im.link.tcp.listen",
            bind = %bind_addr,
            node_id = %self.node_id,
            "realtime tcp link listener started"
        );

        loop {
            // A transient accept error (e.g. EMFILE under load) must not
            // kill the listener: log, back off briefly, and keep accepting.
            let (mut stream, peer_addr) = match listener.accept().await {
                Ok(pair) => pair,
                Err(error) => {
                    warn!(
                        target: "sdkwork.im",
                        event = "im.link.tcp.accept_error",
                        %error,
                        "tcp link accept failed; backing off and continuing"
                    );
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    continue;
                }
            };
            let permit = match self.connection_semaphore.clone().try_acquire_owned() {
                Ok(permit) => permit,
                Err(_) => {
                    warn!(
                        target: "sdkwork.im",
                        event = "im.link.tcp.overload",
                        peer = %peer_addr,
                        "rejecting tcp link connection at capacity"
                    );
                    let _ = stream.shutdown().await;
                    continue;
                }
            };
            let runtime = self.clone();
            tokio::spawn(async move {
                let _permit = permit;
                if let Err(error) = runtime.serve_tcp_connection(stream, peer_addr).await {
                    warn!(
                        target: "sdkwork.im",
                        event = "im.link.tcp.session_error",
                        peer = %peer_addr,
                        %error,
                        "tcp link session ended with error"
                    );
                }
            });
        }
    }

    async fn serve_udp_listener(&self, bind_addr: SocketAddr) -> Result<(), String> {
        let socket = UdpSocket::bind(bind_addr)
            .await
            .map_err(|error| format!("udp link listener failed to bind {bind_addr}: {error}"))?;
        info!(
            target: "sdkwork.im",
            event = "im.link.udp.listen",
            bind = %bind_addr,
            node_id = %self.node_id,
            "realtime udp link listener started"
        );

        let socket = Arc::new(socket);
        let mut buffer = vec![0_u8; CCP_UDP_MAX_DATAGRAM_BYTES];
        loop {
            // Same policy as TCP: a transient recv error logs, backs off
            // briefly, and keeps serving instead of dropping the listener.
            let (length, peer_addr) = match socket.recv_from(&mut buffer).await {
                Ok(pair) => pair,
                Err(error) => {
                    warn!(
                        target: "sdkwork.im",
                        event = "im.link.udp.recv_error",
                        %error,
                        "udp link recv failed; backing off and continuing"
                    );
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    continue;
                }
            };
            // Bound concurrent in-flight datagram tasks with the same
            // connection semaphore used by TCP/QUIC; an unbounded spawn
            // per datagram would let a UDP flood exhaust task memory and
            // the blocking pool.
            let permit = match self.connection_semaphore.clone().try_acquire_owned() {
                Ok(permit) => permit,
                Err(_) => {
                    warn!(
                        target: "sdkwork.im",
                        event = "im.link.udp.overload",
                        peer = %peer_addr,
                        "udp link at connection capacity; dropping datagram"
                    );
                    continue;
                }
            };
            let runtime = self.clone();
            let datagram = buffer[..length].to_vec();
            let reply_socket = socket.clone();
            tokio::spawn(async move {
                let _permit = permit;
                if let Err(error) = runtime
                    .serve_udp_datagram(&reply_socket, peer_addr, datagram.as_slice())
                    .await
                {
                    warn!(
                        target: "sdkwork.im",
                        event = "im.link.udp.session_error",
                        peer = %peer_addr,
                        %error,
                        "udp link datagram handling failed"
                    );
                }
            });
        }
    }

    async fn serve_tcp_connection(
        &self,
        stream: TcpStream,
        peer_addr: SocketAddr,
    ) -> Result<(), String> {
        let (mut reader, mut writer) = tokio::io::split(stream);
        let auth = self
            .complete_stream_link_handshake(
                &mut reader,
                &mut writer,
                TransportBinding::Tcp1,
                LinkTransportKind::Tcp,
                peer_addr,
            )
            .await?;
        info!(
            target: "sdkwork.im",
            event = "im.link.tcp.authenticated",
            peer = %peer_addr,
            node_id = %self.node_id,
            "tcp link session entering realtime loop"
        );
        serve_realtime_framed_session(
            reader,
            writer,
            RealtimeFramedSessionInput {
                transport: TransportBinding::Tcp1,
                auth: auth.context,
                device_id: auth.device_id,
                resume_after_seq: auth.resume_after_seq,
                runtime: self.assembly.realtime_runtime(),
                data_transfer: self.assembly.data_transfer_runtime(),
                route_owner: self.route_registration.clone(),
            },
        )
        .await
    }

    async fn complete_stream_link_handshake<R, W>(
        &self,
        reader: &mut R,
        writer: &mut W,
        binding: TransportBinding,
        transport_kind: LinkTransportKind,
        _peer_addr: SocketAddr,
    ) -> Result<StreamLinkAuthResult, String>
    where
        R: AsyncRead + Unpin,
        W: AsyncWrite + Unpin,
    {
        let handshake_timeout = resolve_handshake_timeout();
        // Wrap the hello/auth_bind reads in a deadline so a peer that opens
        // a socket but never sends the handshake frames cannot hold a
        // connection permit indefinitely.
        let hello_envelope = tokio::time::timeout(
            handshake_timeout,
            read_framed_envelope(reader, binding.clone()),
        )
        .await
        .map_err(|_| {
            format!(
                "link handshake hello timed out after {}s",
                handshake_timeout.as_secs()
            )
        })??;
        let hello = decode_control_frame(&hello_envelope, "hello")?;
        let ControlFrame::Hello(hello_frame) = hello else {
            return Err("first stream frame must be hello".into());
        };
        if hello_frame.binding != binding {
            let message = format!("stream link requires {} binding", binding.protocol_id());
            let _ = send_framed_error_and_close(
                writer,
                binding.clone(),
                "CCP_UNSUPPORTED_BINDING",
                message.as_str(),
            )
            .await;
            return Err(message);
        }

        let mut link_session = LinkSession::new(
            "_pending",
            "_pending",
            "user",
            "_pending",
            None,
            OutboundQueuePolicy::realtime_default(),
        );
        let hello_ack = link_session
            .negotiate_hello(&hello_frame)
            .map_err(map_hello_error)?;
        let resume_negotiated = hello_ack.capabilities.supports("session.resume");
        send_framed_control_frame(writer, binding.clone(), &ControlFrame::HelloAck(hello_ack))
            .await?;

        let auth_envelope = tokio::time::timeout(
            handshake_timeout,
            read_framed_envelope(reader, binding.clone()),
        )
        .await
        .map_err(|_| {
            format!(
                "link handshake auth_bind timed out after {}s",
                handshake_timeout.as_secs()
            )
        })??;
        let auth_bind = decode_control_frame(&auth_envelope, "auth_bind")?;
        let ControlFrame::AuthBind(auth_bind_frame) = auth_bind else {
            return Err("second stream frame must be auth_bind".into());
        };

        let auth = resolve_link_auth_context(&auth_bind_frame, &self.auth_resolver).await?;
        link_session = LinkSession::new(
            auth.tenant_id.as_str(),
            auth.actor_id.as_str(),
            auth.actor_kind.as_str(),
            auth_bind_frame
                .device_id
                .as_deref()
                .or(auth.device_id.as_deref())
                .unwrap_or("_unknown"),
            auth_bind_frame
                .session_id
                .as_deref()
                .or(auth.session_id.as_deref()),
            OutboundQueuePolicy::realtime_default(),
        );
        if !link_session.matches_auth_bind(
            auth_bind_frame.principal_id.as_str(),
            auth_bind_frame.actor_kind.as_str(),
            auth_bind_frame.device_id.as_deref(),
            auth_bind_frame.session_id.as_deref(),
        ) {
            let _ = send_framed_error_and_close(
                writer,
                binding.clone(),
                "CCP_AUTH_FAILED",
                "auth_bind does not match authenticated context",
            )
            .await;
            return Err("auth_bind does not match authenticated context".into());
        }
        link_session.mark_authenticated();

        let device_id = auth_bind_frame
            .device_id
            .clone()
            .or_else(|| auth.device_id.clone())
            .ok_or_else(|| {
                format!(
                    "auth_bind.device_id is required for {} link sessions",
                    binding.protocol_id()
                )
            })?;

        // The route bind performs blocking Redis/Postgres IO. Run it on the
        // blocking thread pool so the async worker can service other
        // connections during the handshake.
        let route_registration = self.route_registration.clone();
        let handshake_auth = auth.clone();
        let handshake_device_id = device_id.clone();
        let protocol_id = binding.protocol_id().to_string();
        tokio::task::spawn_blocking(move || {
            route_registration.prepare_active_client_route(
                &handshake_auth,
                handshake_device_id.as_str(),
                protocol_id.as_str(),
                false,
            )
        })
        .await
        .map_err(|join_error| format!("link handshake blocking task failed: {join_error}"))?
        .map_err(map_api_error)?;

        let connection_key = LinkConnectionKey {
            tenant_id: auth.tenant_id.clone(),
            principal_id: auth.actor_id.clone(),
            device_id: device_id.clone(),
        };
        self.connection_registry.replace(LinkConnectionRecord {
            key: connection_key.clone(),
            transport: transport_kind,
            shard_id: self.shard_dispatcher.shard_for_key(&connection_key),
            session_id: auth.session_id.clone(),
        });

        let auth_ok = ControlFrame::AuthOk(AuthOkFrame {
            tenant_id: auth.tenant_id.clone(),
            principal_id: auth.actor_id.clone(),
            actor_kind: auth.actor_kind.clone(),
            device_id: Some(device_id.clone()),
            session_id: auth.session_id.clone(),
            udp_session_token: None,
            udp_session_ttl_secs: None,
        });
        send_framed_control_frame(writer, binding.clone(), &auth_ok).await?;

        let mut resume_after_seq = None;
        if resume_negotiated {
            let resume_envelope = read_framed_envelope(reader, binding.clone()).await?;
            let session_resume = decode_control_frame(&resume_envelope, "session_resume")?;
            let ControlFrame::SessionResume(session_resume_frame) = session_resume else {
                return Err("third stream frame must be session_resume when negotiated".into());
            };

            // Batch the two blocking Postgres setup calls into a single
            // spawn_blocking hop.
            let resume_runtime = self.assembly.realtime_runtime();
            let resume_tenant = auth.tenant_id.clone();
            let resume_org = auth.organization_id.clone();
            let resume_principal = auth.actor_id.clone();
            let resume_kind = auth.actor_kind.clone();
            let resume_device = device_id.clone();
            let checkpoint = tokio::task::spawn_blocking(
                move || -> Result<crate::realtime::RealtimeWindowCheckpoint, String> {
                    resume_runtime
                        .ensure_client_route_state_for_principal_kind(
                            resume_tenant.as_str(),
                            resume_org.as_str(),
                            resume_principal.as_str(),
                            resume_kind.as_str(),
                            resume_device.as_str(),
                        )
                        .map_err(|error| error.message)?;
                    resume_runtime
                        .window_checkpoint_for_principal_kind(
                            resume_tenant.as_str(),
                            resume_org.as_str(),
                            resume_principal.as_str(),
                            resume_kind.as_str(),
                            resume_device.as_str(),
                        )
                        .map_err(|error| error.message)
                },
            )
            .await
            .map_err(|join_error| format!("resume setup blocking task failed: {join_error}"))??;

            let directive = link_session
                .negotiate_session_resume(
                    &session_resume_frame,
                    checkpoint.latest_realtime_seq,
                    checkpoint.acked_through_seq,
                )
                .map_err(|error| format!("{}: {}", error.code(), error.message()))?;
            resume_after_seq = Some(
                directive
                    .catchup_after_seq
                    .max(checkpoint.trimmed_through_seq),
            );
            send_framed_control_frame(
                writer,
                binding,
                &ControlFrame::SessionResumed(directive.frame),
            )
            .await?;
        }

        Ok(StreamLinkAuthResult {
            context: auth,
            device_id,
            resume_after_seq,
        })
    }

    fn register_udp_data_peer(
        &self,
        auth: &AppContext,
        device_id: &str,
        session_id: Option<&str>,
        peer_addr: SocketAddr,
        socket: Arc<UdpSocket>,
    ) -> Result<(String, u32), String> {
        let ttl_secs = resolve_udp_data_session_ttl();
        let ttl = Duration::from_secs(u64::from(ttl_secs));
        let mut caller = data_caller_from_auth(auth, Some(device_id));
        if let Some(session_id) = session_id {
            caller = caller.with_session(session_id);
        }
        let mut peers = self
            .udp_data_peers
            .lock()
            .map_err(|_| "udp data peer registry poisoned".to_owned())?;
        for peer in peers.values() {
            if peer.caller.tenant_id == caller.tenant_id
                && peer.caller.organization_id == caller.organization_id
                && peer.caller.principal_id == caller.principal_id
                && peer.caller.principal_kind == caller.principal_kind
                && peer.device_id == device_id
            {
                if let Ok(mut addr) = peer.peer_addr.lock() {
                    *addr = peer_addr;
                }
                if let Ok(mut expires_at) = peer.expires_at.lock() {
                    *expires_at = Instant::now() + ttl;
                }
                return Ok((peer.token.clone(), ttl_secs));
            }
        }
        let data_transfer = self.assembly.data_transfer_runtime();
        let (link, receiver) = data_transfer
            .register_link(&caller, device_id)
            .map_err(|error| error.to_string())?;
        let token = format!("udp_{:032x}", rand::random::<u128>());
        let peer_addr_shared = Arc::new(Mutex::new(peer_addr));
        let expires_at = Arc::new(Mutex::new(Instant::now() + ttl));
        peers.insert(
            token.clone(),
            UdpDataPeer {
                token: token.clone(),
                caller: caller.clone(),
                device_id: device_id.to_owned(),
                peer_addr: peer_addr_shared.clone(),
                expires_at: expires_at.clone(),
                link,
            },
        );
        drop(peers);
        let route = CcpRoute::new(
            caller.tenant_id.clone(),
            Some(caller.principal_id.clone()),
            Some(device_id.to_owned()),
        );
        let peers_registry = self.udp_data_peers.clone();
        let device_id_owned = device_id.to_owned();
        let task_token = token.clone();
        tokio::spawn(async move {
            run_udp_data_peer_task(
                socket,
                receiver,
                peer_addr_shared,
                expires_at,
                data_transfer,
                peers_registry,
                task_token,
                route,
                device_id_owned,
            )
            .await;
        });
        Ok((token, ttl_secs))
    }

    fn handle_udp_data_command(
        &self,
        envelope: &CcpEnvelope,
        payload_value: &Value,
        frame_type: &str,
        peer_addr: SocketAddr,
    ) -> Vec<u8> {
        let validation = validate_link_client_business_envelope(
            envelope,
            &LinkClientBusinessFrame {
                frame_type: frame_type.to_owned(),
            },
        );
        if let Err(message) = validation {
            return encode_udp_data_error(&DataTransferError::InvalidRequest(message));
        }
        if !matches!(
            frame_type,
            "data.subscribe" | "data.publish" | "data.publish.chunk" | "data.pull" | "data.ack"
        ) {
            return encode_udp_data_error(&DataTransferError::InvalidRequest(format!(
                "unsupported udp data command: {frame_type}"
            )));
        }
        let Some(token) = payload_value
            .get("dataSessionToken")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            return encode_udp_data_error(&DataTransferError::InvalidRequest(
                "dataSessionToken is required for udp data frames".into(),
            ));
        };
        let peer = {
            let peers = match self.udp_data_peers.lock() {
                Ok(guard) => guard,
                Err(_) => {
                    return encode_udp_data_error(&DataTransferError::Internal(
                        "udp data peer registry poisoned".into(),
                    ));
                }
            };
            match peers.get(token) {
                Some(peer)
                    if peer
                        .expires_at
                        .lock()
                        .map(|expires| Instant::now() < *expires)
                        .unwrap_or(false) =>
                {
                    Some(peer.clone())
                }
                _ => None,
            }
        };
        let Some(peer) = peer else {
            return encode_udp_data_error(&DataTransferError::InvalidRequest(
                "udp data session token is invalid or expired".into(),
            ));
        };
        let bound_peer_addr = peer.peer_addr.lock().ok().map(|addr| *addr);
        if bound_peer_addr != Some(peer_addr) {
            return encode_udp_data_error(&DataTransferError::InvalidRequest(
                "udp data source address does not match session token".into(),
            ));
        }
        if let Ok(mut expires_at) = peer.expires_at.lock() {
            *expires_at =
                Instant::now() + Duration::from_secs(u64::from(resolve_udp_data_session_ttl()));
        }
        let data_transfer = self.assembly.data_transfer_runtime();
        let response = execute_stream_data_command_with_budget(
            &data_transfer,
            &peer.link,
            &peer.caller,
            peer.device_id.as_str(),
            frame_type,
            payload_value,
            UDP_PULL_WINDOW_BYTE_BUDGET,
        );
        let Some((kind, schema, value)) = response else {
            return encode_udp_data_error(&DataTransferError::InvalidRequest(format!(
                "unsupported udp data command: {frame_type}"
            )));
        };
        let route = CcpRoute::new(
            peer.caller.tenant_id.clone(),
            Some(peer.caller.principal_id.clone()),
            Some(peer.device_id.clone()),
        );
        match encode_udp_business_envelope(Some(route), kind, schema, value) {
            Ok(bytes) => bytes,
            Err(error) => encode_udp_data_error(&DataTransferError::Internal(error)),
        }
    }

    async fn serve_udp_datagram(
        &self,
        socket: &Arc<UdpSocket>,
        peer_addr: SocketAddr,
        datagram: &[u8],
    ) -> Result<(), String> {
        let binding = UdpBinding::new();
        let codec = JsonEnvelopeCodec::new();
        let envelope = binding
            .decode_datagram(datagram, &codec)
            .map_err(|error| format!("udp datagram decode failed: {error}"))?;
        if envelope.binding != TransportBinding::Udp1 {
            return Err("udp datagram must use ccp/udp/1 binding".into());
        }

        if matches!(envelope.kind.as_str(), "cmd" | "ack") {
            let payload_value: Value = serde_json::from_str(envelope.payload.as_str())
                .map_err(|error| format!("udp data payload is not valid json: {error}"))?;
            let frame_type = payload_value
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let response_bytes = self.handle_udp_data_command(
                &envelope,
                &payload_value,
                frame_type.as_str(),
                peer_addr,
            );
            socket
                .send_to(response_bytes.as_slice(), peer_addr)
                .await
                .map_err(|error| format!("udp data response send failed: {error}"))?;
            info!(
                target: "sdkwork.im",
                event = "im.link.udp.data_responded",
                peer = %peer_addr,
                frame = frame_type.as_str(),
                "udp data datagram handled"
            );
            return Ok(());
        }

        let response = match decode_control_frame(&envelope, envelope.kind.as_str())? {
            ControlFrame::Hello(hello) => {
                if hello.binding != TransportBinding::Udp1 {
                    ControlFrame::Error(ErrorFrame {
                        code: "CCP_UNSUPPORTED_BINDING".into(),
                        message: "udp link requires ccp/udp/1 binding".into(),
                        retryable: false,
                    })
                } else {
                    let mut link_session = LinkSession::new(
                        "_pending",
                        "_pending",
                        "user",
                        "_pending",
                        None,
                        OutboundQueuePolicy::realtime_default(),
                    );
                    let hello_ack = link_session
                        .negotiate_hello(&hello)
                        .map_err(map_hello_error)?;
                    ControlFrame::HelloAck(hello_ack)
                }
            }
            ControlFrame::AuthBind(auth_bind_frame) => {
                let auth = resolve_link_auth_context(&auth_bind_frame, &self.auth_resolver).await?;
                let mut link_session = LinkSession::new(
                    auth.tenant_id.as_str(),
                    auth.actor_id.as_str(),
                    auth.actor_kind.as_str(),
                    auth_bind_frame
                        .device_id
                        .as_deref()
                        .or(auth.device_id.as_deref())
                        .unwrap_or("_unknown"),
                    auth_bind_frame
                        .session_id
                        .as_deref()
                        .or(auth.session_id.as_deref()),
                    OutboundQueuePolicy::realtime_default(),
                );
                if !link_session.matches_auth_bind(
                    auth_bind_frame.principal_id.as_str(),
                    auth_bind_frame.actor_kind.as_str(),
                    auth_bind_frame.device_id.as_deref(),
                    auth_bind_frame.session_id.as_deref(),
                ) {
                    ControlFrame::Error(ErrorFrame {
                        code: "CCP_AUTH_FAILED".into(),
                        message: "auth_bind does not match authenticated context".into(),
                        retryable: false,
                    })
                } else if auth_bind_frame
                    .device_id
                    .as_ref()
                    .or(auth.device_id.as_ref())
                    .is_none()
                {
                    ControlFrame::Error(ErrorFrame {
                        code: "CCP_AUTH_FAILED".into(),
                        message: "auth_bind.device_id is required for udp link sessions".into(),
                        retryable: false,
                    })
                } else {
                    link_session.mark_authenticated();
                    let device_id = match auth_bind_frame
                        .device_id
                        .clone()
                        .or_else(|| auth.device_id.clone())
                    {
                        Some(value) => value,
                        None => {
                            return Err("udp auth_bind device_id validation failed".into());
                        }
                    };
                    if let Err(error) = self.route_registration.prepare_active_client_route(
                        &auth,
                        device_id.as_str(),
                        TransportBinding::Udp1.protocol_id(),
                        false,
                    ) {
                        ControlFrame::Error(ErrorFrame {
                            code: error.code.into(),
                            message: error.message,
                            retryable: false,
                        })
                    } else {
                        let connection_key = LinkConnectionKey {
                            tenant_id: auth.tenant_id.clone(),
                            principal_id: auth.actor_id.clone(),
                            device_id: device_id.clone(),
                        };
                        let shard_id = self.shard_dispatcher.shard_for_key(&connection_key);
                        self.connection_registry.replace(LinkConnectionRecord {
                            key: connection_key,
                            transport: LinkTransportKind::Udp,
                            shard_id,
                            session_id: auth_bind_frame.session_id.clone(),
                        });
                        let session_id = auth_bind_frame
                            .session_id
                            .as_deref()
                            .or(auth.session_id.as_deref());
                        let (udp_session_token, udp_session_ttl_secs) = self
                            .register_udp_data_peer(
                                &auth,
                                device_id.as_str(),
                                session_id,
                                peer_addr,
                                socket.clone(),
                            )
                            .map_err(|error| {
                                format!("udp data session registration failed: {error}")
                            })?;
                        ControlFrame::AuthOk(AuthOkFrame {
                            tenant_id: auth.tenant_id,
                            principal_id: auth.actor_id,
                            actor_kind: auth.actor_kind,
                            device_id: Some(device_id),
                            session_id: auth_bind_frame.session_id,
                            udp_session_token: Some(udp_session_token),
                            udp_session_ttl_secs: Some(udp_session_ttl_secs),
                        })
                    }
                }
            }
            other => ControlFrame::Error(ErrorFrame {
                code: "CCP_UNEXPECTED_CONTROL_FRAME".into(),
                message: format!("unexpected udp control frame: {}", other.frame_type()),
                retryable: false,
            }),
        };

        let response_envelope = encode_udp_control_envelope(&response)?;
        let _ = &response_envelope;
        socket
            .send_to(response_envelope.as_slice(), peer_addr)
            .await
            .map_err(|error| format!("udp link response send failed: {error}"))?;
        info!(
            target: "sdkwork.im",
            event = "im.link.udp.responded",
            peer = %peer_addr,
            frame = response.frame_type(),
            "udp link datagram handled"
        );
        Ok(())
    }
}

fn resolve_udp_data_session_ttl() -> u32 {
    std::env::var(REALTIME_UDP_DATA_SESSION_TTL_SECS_ENV)
        .ok()
        .and_then(|value| value.trim().parse::<u32>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(REALTIME_UDP_DATA_SESSION_TTL_DEFAULT_SECS)
}

fn encode_udp_business_envelope(
    route: Option<CcpRoute>,
    kind: &str,
    schema: &str,
    payload: Value,
) -> Result<Vec<u8>, String> {
    let trace_id = new_server_trace_id();
    let envelope = CcpEnvelope::new(
        ProtocolVersion::new("ccp", 1, 0),
        TransportBinding::Udp1,
        kind,
        schema,
        None,
        route,
        std::iter::empty::<String>(),
        Some(trace_id),
        payload.to_string(),
    );
    UdpBinding::new()
        .encode(&envelope, &JsonEnvelopeCodec::new())
        .map(|message| message.payload)
        .map_err(|error| format!("udp data envelope encode failed: {error}"))
}

fn encode_udp_data_error(error: &DataTransferError) -> Vec<u8> {
    let payload = data_error_payload(error);
    encode_udp_business_envelope(None, "error", CCP_DATA_ERROR_SCHEMA, payload).unwrap_or_default()
}

#[allow(clippy::too_many_arguments)]
async fn run_udp_data_peer_task(
    socket: Arc<UdpSocket>,
    mut receiver: sdkwork_im_data_transfer::DataLinkReceiver,
    peer_addr: Arc<Mutex<SocketAddr>>,
    expires_at: Arc<Mutex<Instant>>,
    data_transfer: Arc<DataTransferRuntime>,
    peers: Arc<Mutex<HashMap<String, UdpDataPeer>>>,
    token: String,
    route: CcpRoute,
    device_id: String,
) {
    loop {
        let expired = expires_at
            .lock()
            .map(|deadline| Instant::now() >= *deadline)
            .unwrap_or(true);
        if expired {
            break;
        }
        let sleep = tokio::time::sleep(Duration::from_millis(500));
        tokio::pin!(sleep);
        tokio::select! {
            _ = &mut sleep => continue,
            delivery = receiver.recv() => {
                let Some(delivery) = delivery else {
                    break;
                };
                let payload_len = delivery.message.payload.len();
                if payload_len == 0 {
                    continue;
                }
                let chunk_size = data_transfer
                    .config()
                    .udp_fragment_payload_bytes
                    .max(256);
                let fragment_count = payload_len.div_ceil(chunk_size);
                let mut send_failed = false;
                for (index, chunk) in delivery.message.payload.chunks(chunk_size).enumerate() {
                    let fragment = build_fragment_view(
                        &delivery.message,
                        delivery.channel_mode,
                        index,
                        fragment_count,
                        chunk,
                    );
                    let value = match serde_json::to_value(fragment) {
                        Ok(value) => value,
                        Err(_) => {
                            send_failed = true;
                            break;
                        }
                    };
                    let bytes = match encode_udp_business_envelope(
                        Some(route.clone()),
                        "evt",
                        CCP_DATA_FRAGMENT_SCHEMA,
                        value,
                    ) {
                        Ok(bytes) => bytes,
                        Err(_) => {
                            send_failed = true;
                            break;
                        }
                    };
                    let target = peer_addr
                        .lock()
                        .map(|addr| *addr)
                        .unwrap_or_else(|_| SocketAddr::from(([0, 0, 0, 0], 0)));
                    if let Err(error) = socket.send_to(bytes.as_slice(), target).await {
                        warn!(
                            target: "sdkwork.im",
                            event = "im.link.udp.data_push_failed",
                            peer = %target,
                            device_id = %device_id,
                            %error,
                            "udp data push failed"
                        );
                        send_failed = true;
                        break;
                    }
                }
                if send_failed {
                    break;
                }
            }
        }
    }
    if let Ok(mut map) = peers.lock() {
        map.remove(token.as_str());
    }
}

pub fn spawn_link_transport_listeners(
    assembly: RealtimePlaneAssembly,
    node_id: impl Into<String>,
    auth_resolver: RealtimeAuthContextResolver,
) -> Vec<JoinHandle<()>> {
    LinkTransportRuntime::new(assembly, node_id, auth_resolver).spawn_listeners()
}

fn resolve_max_link_connections() -> usize {
    std::env::var(REALTIME_MAX_LINK_CONNECTIONS_ENV)
        .ok()
        .and_then(|value| value.trim().parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(REALTIME_MAX_LINK_CONNECTIONS_DEFAULT)
}

fn resolve_optional_bind_addr(env_key: &str) -> Option<SocketAddr> {
    std::env::var(env_key)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse::<SocketAddr>().ok())
}

async fn resolve_link_auth_context(
    auth_bind: &AuthBindFrame,
    auth_resolver: &RealtimeAuthContextResolver,
) -> Result<AppContext, String> {
    let auth_token = auth_bind
        .auth_token
        .as_deref()
        .ok_or_else(|| "auth_bind.auth_token is required for link transports".to_owned())?;
    let access_token = auth_bind
        .access_token
        .as_deref()
        .ok_or_else(|| "auth_bind.access_token is required for link transports".to_owned())?;
    let mut headers = HeaderMap::new();
    headers.insert(
        header::AUTHORIZATION,
        HeaderValue::from_str(&format!("Bearer {auth_token}"))
            .map_err(|error| format!("invalid auth token header: {error}"))?,
    );
    headers.insert(
        "access-token",
        HeaderValue::from_str(access_token)
            .map_err(|error| format!("invalid access token header: {error}"))?,
    );
    if let Some(device_id) = auth_bind.device_id.as_deref() {
        headers.insert(
            "x-device-id",
            HeaderValue::from_str(device_id)
                .map_err(|error| format!("invalid device id header: {error}"))?,
        );
    }
    resolve_link_auth_context_from_headers(&headers, auth_resolver).await
}

async fn resolve_link_auth_context_from_headers(
    headers: &HeaderMap,
    auth_resolver: &RealtimeAuthContextResolver,
) -> Result<AppContext, String> {
    auth_resolver
        .resolve_from_headers(headers)
        .await
        .map_err(map_app_context_error)
}

fn map_app_context_error(error: AppContextError) -> String {
    format!("link auth context resolution failed: {error}")
}

fn map_api_error(error: ApiError) -> String {
    format!("{}: {}", error.code, error.message)
}

fn map_hello_error(error: LinkHelloError) -> String {
    format!("{}: {}", error.code(), error.message())
}

fn encode_udp_control_envelope(frame: &ControlFrame) -> Result<Vec<u8>, String> {
    let envelope = CcpEnvelope::new(
        ProtocolVersion::new("ccp", 1, 0),
        TransportBinding::Udp1,
        frame.frame_type(),
        format!("ccp.control.{}", frame.frame_type()),
        None,
        None,
        ["control"],
        None,
        serde_json::to_string(frame)
            .map_err(|error| format!("control frame encode failed: {error}"))?,
    );
    UdpBinding::new()
        .encode(&envelope, &JsonEnvelopeCodec::new())
        .map(|message| message.payload)
        .map_err(|error| format!("udp envelope encode failed: {error}"))
}

fn decode_control_frame(
    envelope: &CcpEnvelope,
    expected_kind: &str,
) -> Result<ControlFrame, String> {
    if envelope.kind != expected_kind {
        return Err(format!(
            "expected control frame `{expected_kind}`, got `{}`",
            envelope.kind
        ));
    }
    serde_json::from_str(envelope.payload.as_str())
        .map_err(|error| format!("control frame decode failed: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RealtimeAuthContextResolver;
    use im_app_context::local_service_app_context;
    use sdkwork_im_ccp_binding_tcp::{
        CCP_TCP_FRAME_HEADER_BYTES, CCP_TCP_MAX_FRAME_BYTES, TcpBinding,
    };
    use sdkwork_im_ccp_control::{HelloFrame, SessionResumeFrame};
    use sdkwork_im_ccp_core::CapabilitySet;
    use sdkwork_im_runtime_link::{link_transport_kind_for_binding, tcp_framed_message_length};
    use tokio::io::AsyncReadExt;
    use tokio::net::UdpSocket;

    async fn read_tcp_envelope(stream: &mut TcpStream) -> Result<CcpEnvelope, String> {
        let mut header = [0_u8; CCP_TCP_FRAME_HEADER_BYTES];
        stream
            .read_exact(&mut header)
            .await
            .map_err(|error| format!("tcp frame header read failed: {error}"))?;
        let frame_length = tcp_framed_message_length(&header)
            .map_err(|error| format!("tcp frame header invalid: {error}"))?;
        let payload_length = frame_length - CCP_TCP_FRAME_HEADER_BYTES;
        if payload_length > CCP_TCP_MAX_FRAME_BYTES {
            return Err("tcp frame payload exceeds maximum size".into());
        }
        let mut payload = vec![0_u8; payload_length];
        stream
            .read_exact(&mut payload)
            .await
            .map_err(|error| format!("tcp frame payload read failed: {error}"))?;
        let mut framed = Vec::with_capacity(frame_length);
        framed.extend_from_slice(&header);
        framed.extend_from_slice(&payload);
        TcpBinding::new()
            .decode_framed(&framed, &JsonEnvelopeCodec::new())
            .map_err(|error| format!("tcp envelope decode failed: {error}"))
    }

    async fn send_tcp_control_frame(
        stream: &mut TcpStream,
        frame: &ControlFrame,
    ) -> Result<(), String> {
        let envelope = encode_tcp_control_envelope(frame)?;
        stream
            .write_all(envelope.as_slice())
            .await
            .map_err(|error| format!("tcp frame write failed: {error}"))?;
        stream
            .flush()
            .await
            .map_err(|error| format!("tcp frame flush failed: {error}"))
    }

    fn encode_tcp_control_envelope(frame: &ControlFrame) -> Result<Vec<u8>, String> {
        let binding = TransportBinding::Tcp1;
        let envelope = CcpEnvelope::new(
            ProtocolVersion::new("ccp", 1, 0),
            binding,
            frame.frame_type(),
            format!("ccp.control.{}", frame.frame_type()),
            None,
            None,
            ["control"],
            None,
            serde_json::to_string(frame)
                .map_err(|error| format!("control frame encode failed: {error}"))?,
        );
        TcpBinding::new()
            .encode(&envelope, &JsonEnvelopeCodec::new())
            .map(|message| message.framed)
            .map_err(|error| format!("tcp envelope encode failed: {error}"))
    }

    fn test_auth_bind_frame() -> AuthBindFrame {
        let context = local_service_app_context("100001", "1", "user", Some("d_tcp"), ["*"]);
        let headers = im_app_context::build_dual_token_headers_for_context(
            &context,
            context.permission_scope.iter(),
        );
        AuthBindFrame {
            principal_id: "1".into(),
            device_id: Some("d_tcp".into()),
            session_id: Some("s_demo".into()),
            actor_kind: "user".into(),
            auth_token: headers
                .get(header::AUTHORIZATION)
                .and_then(|value| value.to_str().ok())
                .map(|value| value.strip_prefix("Bearer ").unwrap_or(value).to_owned()),
            access_token: headers
                .get("access-token")
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned),
        }
    }

    fn encode_tcp_business_frame(schema: &str, kind: &str, payload: serde_json::Value) -> Vec<u8> {
        let envelope = CcpEnvelope::new(
            ProtocolVersion::new("ccp", 1, 0),
            TransportBinding::Tcp1,
            kind,
            schema,
            None,
            None,
            std::iter::empty::<String>(),
            None,
            payload.to_string(),
        );
        TcpBinding::new()
            .encode(&envelope, &JsonEnvelopeCodec::new())
            .expect("tcp business frame should encode")
            .framed
    }

    #[tokio::test]
    async fn test_tcp_link_listener_completes_hello_auth_handshake() {
        let assembly = RealtimePlaneAssembly::default();
        assembly.bind_node_runtime("node_tcp_test");
        let runtime = LinkTransportRuntime::new(
            assembly,
            "node_tcp_test",
            RealtimeAuthContextResolver::default(),
        );
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("tcp listener should bind");
        let address = listener.local_addr().expect("listener address");
        let server = tokio::spawn({
            let runtime = runtime.clone();
            async move {
                let (stream, _) = listener.accept().await.expect("tcp accept");
                runtime
                    .serve_tcp_connection(stream, address)
                    .await
                    .expect("tcp session should succeed");
            }
        });

        let mut client = TcpStream::connect(address)
            .await
            .expect("tcp client should connect");
        let hello = ControlFrame::Hello(HelloFrame {
            protocol: ProtocolVersion::new("ccp", 1, 0),
            binding: TransportBinding::Tcp1,
            capabilities: CapabilitySet::from_iter(["control", "negotiation", "auth", "session"]),
            trace_id: Some("trace_tcp".into()),
        });
        send_tcp_control_frame(&mut client, &hello)
            .await
            .expect("hello should send");

        let hello_ack_envelope = read_tcp_envelope(&mut client)
            .await
            .expect("hello ack should arrive");
        assert_eq!(hello_ack_envelope.kind, "hello_ack");

        let auth_bind = ControlFrame::AuthBind(test_auth_bind_frame());
        send_tcp_control_frame(&mut client, &auth_bind)
            .await
            .expect("auth bind should send");
        let auth_ok_envelope = read_tcp_envelope(&mut client)
            .await
            .expect("auth ok should arrive");
        assert_eq!(auth_ok_envelope.kind, "auth_ok");

        let connected_envelope = read_tcp_envelope(&mut client)
            .await
            .expect("realtime.connected should arrive");
        assert_eq!(connected_envelope.kind, "evt");
        let connected_payload: serde_json::Value =
            serde_json::from_str(connected_envelope.payload.as_str()).expect("connected json");
        assert_eq!(connected_payload["type"], "realtime.connected");

        client.shutdown().await.expect("client shutdown");
        server.abort();
    }

    #[tokio::test]
    async fn test_tcp_link_listener_completes_session_resume_when_negotiated() {
        let assembly = RealtimePlaneAssembly::default();
        assembly.bind_node_runtime("node_tcp_resume_test");
        let runtime = LinkTransportRuntime::new(
            assembly,
            "node_tcp_resume_test",
            RealtimeAuthContextResolver::default(),
        );
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("tcp listener should bind");
        let address = listener.local_addr().expect("listener address");
        let server = tokio::spawn({
            let runtime = runtime.clone();
            async move {
                let (stream, _) = listener.accept().await.expect("tcp accept");
                runtime
                    .serve_tcp_connection(stream, address)
                    .await
                    .expect("tcp session should succeed");
            }
        });

        let mut client = TcpStream::connect(address)
            .await
            .expect("tcp client should connect");
        let hello = ControlFrame::Hello(HelloFrame {
            protocol: ProtocolVersion::new("ccp", 1, 0),
            binding: TransportBinding::Tcp1,
            capabilities: CapabilitySet::from_iter([
                "control",
                "negotiation",
                "auth",
                "session",
                "session.resume",
            ]),
            trace_id: Some("trace_tcp_resume".into()),
        });
        send_tcp_control_frame(&mut client, &hello)
            .await
            .expect("hello should send");

        let hello_ack_envelope = read_tcp_envelope(&mut client)
            .await
            .expect("hello ack should arrive");
        assert_eq!(hello_ack_envelope.kind, "hello_ack");

        send_tcp_control_frame(&mut client, &ControlFrame::AuthBind(test_auth_bind_frame()))
            .await
            .expect("auth bind should send");
        let auth_ok_envelope = read_tcp_envelope(&mut client)
            .await
            .expect("auth ok should arrive");
        assert_eq!(auth_ok_envelope.kind, "auth_ok");

        send_tcp_control_frame(
            &mut client,
            &ControlFrame::SessionResume(SessionResumeFrame {
                session_id: "s_demo".into(),
                last_acked_seq: None,
            }),
        )
        .await
        .expect("session_resume should send");
        let session_resumed = read_tcp_envelope(&mut client)
            .await
            .expect("session_resumed should arrive");
        assert_eq!(session_resumed.kind, "session_resumed");

        let connected_envelope = read_tcp_envelope(&mut client)
            .await
            .expect("realtime.connected should arrive");
        assert_eq!(connected_envelope.kind, "evt");
        let connected_payload: serde_json::Value =
            serde_json::from_str(connected_envelope.payload.as_str()).expect("connected json");
        assert_eq!(connected_payload["type"], "realtime.connected");

        client.shutdown().await.expect("client shutdown");
        server.abort();
    }

    #[tokio::test]
    async fn test_tcp_link_session_receives_live_push_event_window() {
        let assembly = RealtimePlaneAssembly::default();
        assembly.bind_node_runtime("node_tcp_push_test");
        let runtime = LinkTransportRuntime::new(
            assembly,
            "node_tcp_push_test",
            RealtimeAuthContextResolver::default(),
        );
        let delivery_runtime = runtime.assembly().realtime_runtime();
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("tcp listener should bind");
        let address = listener.local_addr().expect("listener address");
        let server = tokio::spawn({
            let runtime = runtime.clone();
            async move {
                let (stream, _) = listener.accept().await.expect("tcp accept");
                runtime
                    .serve_tcp_connection(stream, address)
                    .await
                    .expect("tcp session should succeed");
            }
        });

        let mut client = TcpStream::connect(address)
            .await
            .expect("tcp client should connect");
        let hello = ControlFrame::Hello(HelloFrame {
            protocol: ProtocolVersion::new("ccp", 1, 0),
            binding: TransportBinding::Tcp1,
            capabilities: CapabilitySet::from_iter(["control", "negotiation", "auth", "session"]),
            trace_id: Some("trace_tcp_push".into()),
        });
        send_tcp_control_frame(&mut client, &hello)
            .await
            .expect("hello should send");
        let _hello_ack = read_tcp_envelope(&mut client)
            .await
            .expect("hello ack should arrive");

        send_tcp_control_frame(&mut client, &ControlFrame::AuthBind(test_auth_bind_frame()))
            .await
            .expect("auth bind should send");
        let _auth_ok = read_tcp_envelope(&mut client)
            .await
            .expect("auth ok should arrive");
        let connected = read_tcp_envelope(&mut client)
            .await
            .expect("realtime.connected should arrive");
        assert_eq!(connected.schema, "cc.realtime.connected.v1");

        client
            .write_all(
                encode_tcp_business_frame(
                    "cc.realtime.subscriptions.sync.v1",
                    "cmd",
                    serde_json::json!({
                        "type": "subscriptions.sync",
                        "items": [{
                            "scopeType": "conversation",
                            "scopeId": "c_demo",
                            "eventTypes": ["message.posted"]
                        }]
                    }),
                )
                .as_slice(),
            )
            .await
            .expect("subscription sync should send");
        client.flush().await.expect("flush should succeed");

        let synced = read_tcp_envelope(&mut client)
            .await
            .expect("subscriptions.synced should arrive");
        assert_eq!(synced.schema, "cc.realtime.subscriptions.synced.v1");

        delivery_runtime
            .publish_scope_event_for_principal_kind(
                "100001",
                "default",
                "1",
                "user",
                "conversation",
                "c_demo",
                "message.posted",
                serde_json::json!({
                    "type": "message.posted",
                    "messageId": "msg_tcp_push_1",
                    "summary": "hello tcp push"
                })
                .to_string(),
                vec!["d_tcp".into()],
            )
            .expect("live publish should succeed");

        let pushed = read_tcp_envelope(&mut client)
            .await
            .expect("push window should arrive");
        assert_eq!(pushed.schema, "cc.realtime.event.window.v1");
        let pushed_payload: serde_json::Value =
            serde_json::from_str(pushed.payload.as_str()).expect("push json");
        assert_eq!(pushed_payload["type"], "event.window");
        assert_eq!(pushed_payload["reason"], "push");
        assert_eq!(pushed_payload["window"]["deviceId"], "d_tcp");
        assert_eq!(
            pushed_payload["window"]["items"].as_array().expect("items")[0]["eventType"],
            "message.posted"
        );

        client.shutdown().await.expect("client shutdown");
        server.abort();
    }

    #[tokio::test]
    async fn test_udp_link_listener_completes_auth_bind_and_registers_route() {
        let assembly = RealtimePlaneAssembly::default();
        assembly.bind_node_runtime("node_udp_auth_test");
        let runtime = LinkTransportRuntime::new(
            assembly,
            "node_udp_auth_test",
            RealtimeAuthContextResolver::default(),
        );
        let socket = UdpSocket::bind("127.0.0.1:0")
            .await
            .expect("udp socket should bind");
        let address = socket.local_addr().expect("udp address");
        let socket = Arc::new(socket);
        let server = tokio::spawn({
            let runtime = runtime.clone();
            let socket = socket.clone();
            async move {
                let mut buffer = vec![0_u8; CCP_UDP_MAX_DATAGRAM_BYTES];
                for _ in 0..2 {
                    let (length, peer) = socket.recv_from(&mut buffer).await.expect("udp recv");
                    runtime
                        .serve_udp_datagram(&socket, peer, &buffer[..length])
                        .await
                        .expect("udp datagram should be handled");
                }
            }
        });

        let client = UdpSocket::bind("127.0.0.1:0")
            .await
            .expect("udp client should bind");
        let hello = ControlFrame::Hello(HelloFrame {
            protocol: ProtocolVersion::new("ccp", 1, 0),
            binding: TransportBinding::Udp1,
            capabilities: CapabilitySet::from_iter(["control", "negotiation", "auth"]),
            trace_id: None,
        });
        client
            .send_to(
                encode_udp_control_envelope(&hello)
                    .expect("hello datagram")
                    .as_slice(),
                address,
            )
            .await
            .expect("hello datagram should send");
        let mut response = vec![0_u8; CCP_UDP_MAX_DATAGRAM_BYTES];
        let (length, _) = client.recv_from(&mut response).await.expect("hello ack");
        let hello_ack = UdpBinding::new()
            .decode_datagram(&response[..length], &JsonEnvelopeCodec::new())
            .expect("hello ack decode");
        assert_eq!(hello_ack.kind, "hello_ack");

        client
            .send_to(
                encode_udp_control_envelope(&ControlFrame::AuthBind(test_auth_bind_frame()))
                    .expect("auth bind datagram")
                    .as_slice(),
                address,
            )
            .await
            .expect("auth bind datagram should send");
        let (length, _) = client.recv_from(&mut response).await.expect("auth ok");
        let auth_ok = UdpBinding::new()
            .decode_datagram(&response[..length], &JsonEnvelopeCodec::new())
            .expect("auth ok decode");
        assert_eq!(auth_ok.kind, "auth_ok");

        let route = runtime
            .assembly()
            .realtime_cluster()
            .resolve_client_route_for_principal_kind("100001", "default", "1", "user", "d_tcp")
            .expect("udp auth bind should register client route");
        assert_eq!(route.connection_kind, TransportBinding::Udp1.protocol_id());

        server.abort();
    }

    #[tokio::test]
    async fn test_udp_link_listener_responds_to_hello_datagram() {
        let runtime = LinkTransportRuntime::new(
            RealtimePlaneAssembly::default(),
            "node_udp_test",
            RealtimeAuthContextResolver::default(),
        );
        let socket = UdpSocket::bind("127.0.0.1:0")
            .await
            .expect("udp socket should bind");
        let address = socket.local_addr().expect("udp address");
        let socket = Arc::new(socket);
        let server = tokio::spawn({
            let runtime = runtime.clone();
            let socket = socket.clone();
            async move {
                let mut buffer = vec![0_u8; CCP_UDP_MAX_DATAGRAM_BYTES];
                let (length, peer) = socket.recv_from(&mut buffer).await.expect("udp recv");
                runtime
                    .serve_udp_datagram(&socket, peer, &buffer[..length])
                    .await
                    .expect("udp datagram should be handled");
            }
        });

        let client = UdpSocket::bind("127.0.0.1:0")
            .await
            .expect("udp client should bind");
        let hello = ControlFrame::Hello(HelloFrame {
            protocol: ProtocolVersion::new("ccp", 1, 0),
            binding: TransportBinding::Udp1,
            capabilities: CapabilitySet::from_iter(["control", "negotiation"]),
            trace_id: None,
        });
        let datagram = encode_udp_control_envelope(&hello).expect("hello datagram");
        client
            .send_to(datagram.as_slice(), address)
            .await
            .expect("hello datagram should send");

        let mut response = vec![0_u8; CCP_UDP_MAX_DATAGRAM_BYTES];
        let (length, _) = client.recv_from(&mut response).await.expect("udp response");
        let envelope = UdpBinding::new()
            .decode_datagram(&response[..length], &JsonEnvelopeCodec::new())
            .expect("response decode");
        assert_eq!(envelope.kind, "hello_ack");
        server.abort();
    }

    #[test]
    fn test_link_transport_kind_mapping_covers_tcp_udp_and_quic() {
        assert_eq!(
            link_transport_kind_for_binding(&TransportBinding::Tcp1),
            Some(LinkTransportKind::Tcp)
        );
        assert_eq!(
            link_transport_kind_for_binding(&TransportBinding::Udp1),
            Some(LinkTransportKind::Udp)
        );
        assert_eq!(
            link_transport_kind_for_binding(&TransportBinding::Quic1),
            Some(LinkTransportKind::Quic)
        );
    }

    fn auth_bind_frame_for(user_id: &str, device_id: &str) -> AuthBindFrame {
        let context = local_service_app_context("100001", user_id, "user", Some(device_id), ["*"]);
        let headers = im_app_context::build_dual_token_headers_for_context(
            &context,
            context.permission_scope.iter(),
        );
        AuthBindFrame {
            principal_id: user_id.into(),
            device_id: Some(device_id.into()),
            session_id: Some("s_demo".into()),
            actor_kind: "user".into(),
            auth_token: headers
                .get(header::AUTHORIZATION)
                .and_then(|value| value.to_str().ok())
                .map(|value| value.strip_prefix("Bearer ").unwrap_or(value).to_owned()),
            access_token: headers
                .get("access-token")
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned),
        }
    }

    fn encode_udp_business_datagram(
        schema: &str,
        kind: &str,
        payload: Value,
    ) -> Vec<u8> {
        let envelope = CcpEnvelope::new(
            ProtocolVersion::new("ccp", 1, 0),
            TransportBinding::Udp1,
            kind,
            schema,
            None,
            None,
            std::iter::empty::<String>(),
            None,
            payload.to_string(),
        );
        UdpBinding::new()
            .encode(&envelope, &JsonEnvelopeCodec::new())
            .expect("udp business datagram should encode")
            .payload
    }

    fn ensure_dev_test_environment() {
        // SAFETY: link transport integration tests run within the test binary
        // and require the dev header-only AppContext fallback; the reviewed
        // process-identity env site is allowed locally by the workspace lint.
        #[allow(unsafe_code)]
        unsafe {
            std::env::set_var("SDKWORK_IM_ENVIRONMENT", "dev");
            std::env::set_var("SDKWORK_IM_APP_CONTEXT_REQUIRE_SIGNATURE", "false");
            std::env::set_var("SDKWORK_IM_ALLOW_UNSIGNED_TOKENS", "true");
        }
    }

    async fn udp_authenticate(
        client: &UdpSocket,
        address: SocketAddr,
        user_id: &str,
        device_id: &str,
    ) -> String {
        let hello = ControlFrame::Hello(HelloFrame {
            protocol: ProtocolVersion::new("ccp", 1, 0),
            binding: TransportBinding::Udp1,
            capabilities: CapabilitySet::from_iter(["control", "negotiation", "auth"]),
            trace_id: None,
        });
        client
            .send_to(
                encode_udp_control_envelope(&hello)
                    .expect("hello datagram")
                    .as_slice(),
                address,
            )
            .await
            .expect("hello send");
        let mut response = vec![0_u8; CCP_UDP_MAX_DATAGRAM_BYTES];
        let (length, _) = tokio::time::timeout(
            Duration::from_secs(2),
            client.recv_from(&mut response),
        )
        .await
        .expect("hello_ack timeout")
        .expect("hello_ack recv");
        let hello_ack = UdpBinding::new()
            .decode_datagram(&response[..length], &JsonEnvelopeCodec::new())
            .expect("hello_ack decode");
        assert_eq!(hello_ack.kind, "hello_ack");

        client
            .send_to(
                encode_udp_control_envelope(&ControlFrame::AuthBind(auth_bind_frame_for(
                    user_id, device_id,
                )))
                .expect("auth_bind datagram")
                .as_slice(),
                address,
            )
            .await
            .expect("auth_bind send");
        let (length, _) = tokio::time::timeout(
            Duration::from_secs(2),
            client.recv_from(&mut response),
        )
        .await
        .expect("auth_ok timeout")
        .expect("auth_ok recv");
        let auth_ok = UdpBinding::new()
            .decode_datagram(&response[..length], &JsonEnvelopeCodec::new())
            .expect("auth_ok decode");
        assert_eq!(auth_ok.kind, "auth_ok");
        let payload: Value = serde_json::from_str(auth_ok.payload.as_str()).expect("auth_ok json");
        payload["data"]["udp_session_token"]
            .as_str()
            .expect("auth_ok udp token")
            .to_owned()
    }

    async fn recv_udp_envelope(
        client: &UdpSocket,
    ) -> CcpEnvelope {
        let mut buffer = vec![0_u8; CCP_UDP_MAX_DATAGRAM_BYTES];
        let (length, _) = tokio::time::timeout(
            Duration::from_secs(3),
            client.recv_from(&mut buffer),
        )
        .await
        .expect("udp envelope timeout")
        .expect("udp envelope recv");
        UdpBinding::new()
            .decode_datagram(&buffer[..length], &JsonEnvelopeCodec::new())
            .expect("udp envelope decode")
    }

    #[tokio::test]
    async fn test_udp_data_channel_subscribe_publish_and_push() {
        ensure_dev_test_environment();
        let assembly = RealtimePlaneAssembly::default();
        assembly.bind_node_runtime("node_udp_data_test");
        let runtime = LinkTransportRuntime::new(
            assembly.clone(),
            "node_udp_data_test",
            RealtimeAuthContextResolver::default(),
        );
        let data_runtime = assembly.data_transfer_runtime();
        let owner = sdkwork_im_data_transfer::model::DataCaller::new("100001", "0", "1", "user")
            .with_device("d_udp1");
        let channel = data_runtime
            .create_channel(
                &owner,
                sdkwork_im_data_transfer::model::CreateChannelRequest {
                    name: Some("udp-data".into()),
                    mode: sdkwork_im_data_transfer::model::DataChannelMode::Group,
                    delivery_class: Some(
                        sdkwork_im_data_transfer::model::DataDeliveryTier::Realtime,
                    ),
                    allowed_protocols: Some(vec![
                        sdkwork_im_data_transfer::model::DataTransportProtocol::Udp,
                    ]),
                    ..Default::default()
                },
            )
            .expect("channel")
            .channel;
        data_runtime
            .add_member(
                &owner,
                channel.channel_id.as_str(),
                "2",
                "user",
                Some(sdkwork_im_data_transfer::model::DataMemberRole::Member),
            )
            .expect("add member");

        let socket = Arc::new(UdpSocket::bind("127.0.0.1:0").await.expect("udp bind"));
        let address = socket.local_addr().expect("udp address");
        let server = tokio::spawn({
            let runtime = runtime.clone();
            let socket = socket.clone();
            async move {
                let mut buffer = vec![0_u8; CCP_UDP_MAX_DATAGRAM_BYTES];
                loop {
                    let (length, peer) = match socket.recv_from(&mut buffer).await {
                        Ok(pair) => pair,
                        Err(_) => break,
                    };
                    let datagram = buffer[..length].to_vec();
                    let runtime = runtime.clone();
                    let socket = socket.clone();
                    tokio::spawn(async move {
                        let _ = runtime
                            .serve_udp_datagram(&socket, peer, datagram.as_slice())
                            .await;
                    });
                }
            }
        });

        let client_one = UdpSocket::bind("127.0.0.1:0").await.expect("client one");
        let client_two = UdpSocket::bind("127.0.0.1:0").await.expect("client two");
        let token_one = udp_authenticate(&client_one, address, "1", "d_udp1").await;
        let token_two = udp_authenticate(&client_two, address, "2", "d_udp2").await;

        // A session token is bound to the source address that authenticated it.
        let spoof_client = UdpSocket::bind("127.0.0.1:0").await.expect("spoof socket");
        let spoof_publish = encode_udp_business_datagram(
            "cc.data.publish.v1",
            "cmd",
            serde_json::json!({
                "type": "data.publish",
                "channelId": channel.channel_id,
                "clientMessageId": "udp-spoof-1",
                "protocol": "udp",
                "payload": sdkwork_utils_rust::base64_encode(b"spoof"),
                "dataSessionToken": token_one
            }),
        );
        spoof_client
            .send_to(spoof_publish.as_slice(), address)
            .await
            .expect("spoof publish send");
        let spoof_response = recv_udp_envelope(&spoof_client).await;
        assert_eq!(spoof_response.schema, "cc.data.error.v1");
        let spoof_payload: Value =
            serde_json::from_str(spoof_response.payload.as_str()).expect("spoof error json");
        assert_eq!(spoof_payload["code"], "data_request_invalid");

        for (client, token) in [(&client_one, &token_one), (&client_two, &token_two)] {
            let subscribe = encode_udp_business_datagram(
                "cc.data.subscribe.v1",
                "cmd",
                serde_json::json!({
                    "type": "data.subscribe",
                    "channelIds": [channel.channel_id],
                    "dataSessionToken": token
                }),
            );
            client
                .send_to(subscribe.as_slice(), address)
                .await
                .expect("subscribe send");
            let subscribed = recv_udp_envelope(client).await;
            assert_eq!(subscribed.schema, "cc.data.subscribed.v1");
        }

        let large_payload: Vec<u8> = (0..3_000u32)
            .map(|value| (value % 251) as u8)
            .collect();
        let payload = sdkwork_utils_rust::base64_encode(large_payload.as_slice());
        let client_one_publish = encode_udp_business_datagram(
            "cc.data.publish.v1",
            "cmd",
            serde_json::json!({
                "type": "data.publish",
                "channelId": channel.channel_id,
                "clientMessageId": "udp-move-1",
                "protocol": "udp",
                "payload": payload,
                "dataSessionToken": token_one
            }),
        );
        client_one
            .send_to(client_one_publish.as_slice(), address)
            .await
            .expect("publish send");
        let published = recv_udp_envelope(&client_one).await;
        assert_eq!(published.schema, "cc.data.published.v1");
        let published_payload: Value =
            serde_json::from_str(published.payload.as_str()).expect("published json");
        assert_eq!(published_payload["message"]["seq"], "1");

        let mut fragments: Vec<(u32, Value)> = Vec::new();
        let mut expected_count = 0u32;
        loop {
            let pushed = recv_udp_envelope(&client_two).await;
            assert_eq!(pushed.schema, "cc.data.fragment.v1");
            let pushed_payload: Value =
                serde_json::from_str(pushed.payload.as_str()).expect("fragment json");
            assert_eq!(pushed_payload["channelId"], channel.channel_id);
            assert_eq!(pushed_payload["seq"], "1");
            if expected_count == 0 {
                expected_count = pushed_payload["fragmentCount"]
                    .as_u64()
                    .expect("fragment count") as u32;
                assert!(expected_count > 1, "large udp payload must fragment");
            }
            let index = pushed_payload["fragmentIndex"]
                .as_u64()
                .expect("fragment index") as u32;
            fragments.push((index, pushed_payload));
            if fragments.len() == expected_count as usize {
                break;
            }
        }
        fragments.sort_by_key(|(index, _)| *index);
        let mut reassembled = Vec::new();
        for (expected_index, (index, fragment)) in fragments.iter().enumerate() {
            assert_eq!(*index as usize, expected_index);
            let chunk = sdkwork_utils_rust::base64_decode(
                fragment["payload"].as_str().expect("fragment payload"),
            )
            .expect("fragment base64");
            reassembled.extend_from_slice(chunk.as_slice());
        }
        assert_eq!(reassembled, large_payload);
        let expected_checksum =
            sdkwork_im_data_transfer::fragment::payload_checksum(large_payload.as_slice())
                .to_string();
        assert_eq!(fragments[0].1["checksum"].as_str(), Some(expected_checksum.as_str()));

        // Chunked publish over UDP: chunks arrive out of order and are reassembled per link.
        let chunked_payload: Vec<u8> = (0..24 * 1024)
            .map(|value| (value % 251) as u8)
            .collect();
        let chunk_size = 12 * 1024;
        let chunk_count = chunked_payload.len().div_ceil(chunk_size);
        let chunked_checksum =
            sdkwork_im_data_transfer::fragment::payload_checksum(chunked_payload.as_slice())
                .to_string();
        for chunk_index in [1usize, 0usize] {
            let start = chunk_index * chunk_size;
            let end = (start + chunk_size).min(chunked_payload.len());
            let datagram = encode_udp_business_datagram(
                "cc.data.publish.chunk.v1",
                "cmd",
                serde_json::json!({
                    "type": "data.publish.chunk",
                    "uploadId": "udp-upload-1",
                    "channelId": channel.channel_id,
                    "chunkIndex": chunk_index,
                    "chunkCount": chunk_count,
                    "totalBytes": (chunked_payload.len() as u64).to_string(),
                    "checksum": chunked_checksum,
                    "clientMessageId": "udp-chunked-1",
                    "deliveryClass": "standard",
                    "protocol": "udp",
                    "payload": sdkwork_utils_rust::base64_encode(&chunked_payload[start..end]),
                    "dataSessionToken": token_one
                }),
            );
            client_one
                .send_to(datagram.as_slice(), address)
                .await
                .expect("chunk publish send");
            let response = recv_udp_envelope(&client_one).await;
            let body: Value =
                serde_json::from_str(response.payload.as_str()).expect("chunk response json");
            if chunk_index == 0 {
                assert_eq!(response.schema, "cc.data.published.v1");
                assert_eq!(body["type"], "data.published");
                assert_eq!(body["payloadOmitted"], true);
                assert_eq!(body["message"]["payload"], "");
                assert_eq!(body["message"]["seq"], "2");
                assert_eq!(body["message"]["clientMessageId"], "udp-chunked-1");
            } else {
                assert_eq!(response.schema, "cc.data.publish.chunk_ack.v1");
                assert_eq!(body["type"], "data.publish.chunk_ack");
                assert_eq!(body["uploadId"], "udp-upload-1");
                assert_eq!(body["chunkIndex"], 1);
            }
        }
        let mut chunked_fragments: Vec<(u32, Value)> = Vec::new();
        let mut chunked_fragment_count = 0u32;
        loop {
            let pushed = recv_udp_envelope(&client_two).await;
            assert_eq!(pushed.schema, "cc.data.fragment.v1");
            let pushed_payload: Value =
                serde_json::from_str(pushed.payload.as_str()).expect("chunked fragment json");
            assert_eq!(pushed_payload["seq"], "2");
            assert_eq!(pushed_payload["clientMessageId"], "udp-chunked-1");
            if chunked_fragment_count == 0 {
                chunked_fragment_count = pushed_payload["fragmentCount"]
                    .as_u64()
                    .expect("chunked fragment count") as u32;
            }
            let index = pushed_payload["fragmentIndex"]
                .as_u64()
                .expect("chunked fragment index") as u32;
            chunked_fragments.push((index, pushed_payload));
            if chunked_fragments.len() == chunked_fragment_count as usize {
                break;
            }
        }
        chunked_fragments.sort_by_key(|(index, _)| *index);
        let mut reassembled_chunked = Vec::new();
        for (expected_index, (index, fragment)) in chunked_fragments.iter().enumerate() {
            assert_eq!(*index as usize, expected_index);
            let chunk = sdkwork_utils_rust::base64_decode(
                fragment["payload"].as_str().expect("chunked fragment payload"),
            )
            .expect("chunked fragment base64");
            reassembled_chunked.extend_from_slice(chunk.as_slice());
        }
        assert_eq!(reassembled_chunked, chunked_payload);
        server.abort();
    }

    #[tokio::test]
    async fn test_tcp_data_channel_subscribe_and_receive_push() {
        ensure_dev_test_environment();
        let assembly = RealtimePlaneAssembly::default();
        assembly.bind_node_runtime("node_tcp_data_test");
        let runtime = LinkTransportRuntime::new(
            assembly.clone(),
            "node_tcp_data_test",
            RealtimeAuthContextResolver::default(),
        );
        let data_runtime = assembly.data_transfer_runtime();
        let owner = sdkwork_im_data_transfer::model::DataCaller::new("100001", "0", "1", "user")
            .with_device("d_owner_tcp");
        let channel = data_runtime
            .create_channel(
                &owner,
                sdkwork_im_data_transfer::model::CreateChannelRequest {
                    name: Some("tcp-data".into()),
                    mode: sdkwork_im_data_transfer::model::DataChannelMode::Group,
                    delivery_class: Some(
                        sdkwork_im_data_transfer::model::DataDeliveryTier::Standard,
                    ),
                    allowed_protocols: Some(vec![
                        sdkwork_im_data_transfer::model::DataTransportProtocol::Tcp,
                    ]),
                    ..Default::default()
                },
            )
            .expect("channel")
            .channel;
        data_runtime
            .add_member(
                &owner,
                channel.channel_id.as_str(),
                "2",
                "user",
                Some(sdkwork_im_data_transfer::model::DataMemberRole::Member),
            )
            .expect("add member");

        let listener = TcpListener::bind("127.0.0.1:0").await.expect("tcp bind");
        let address = listener.local_addr().expect("tcp address");
        let server = tokio::spawn({
            let runtime = runtime.clone();
            async move {
                let (stream, _) = listener.accept().await.expect("tcp accept");
                runtime
                    .serve_tcp_connection(stream, address)
                    .await
                    .expect("tcp session");
            }
        });

        let mut client = TcpStream::connect(address).await.expect("tcp connect");
        send_tcp_control_frame(
            &mut client,
            &ControlFrame::Hello(HelloFrame {
                protocol: ProtocolVersion::new("ccp", 1, 0),
                binding: TransportBinding::Tcp1,
                capabilities: CapabilitySet::from_iter(["control", "negotiation", "auth", "session"]),
                trace_id: None,
            }),
        )
        .await
        .expect("hello send");
        let _hello_ack = read_tcp_envelope(&mut client).await.expect("hello ack");
        send_tcp_control_frame(
            &mut client,
            &ControlFrame::AuthBind(auth_bind_frame_for("2", "d_member_tcp")),
        )
        .await
        .expect("auth send");
        let _auth_ok = read_tcp_envelope(&mut client).await.expect("auth ok");
        let connected = read_tcp_envelope(&mut client).await.expect("connected");
        assert_eq!(connected.schema, "cc.realtime.connected.v1");

        let subscribe = encode_tcp_business_frame(
            "cc.data.subscribe.v1",
            "cmd",
            serde_json::json!({
                "type": "data.subscribe",
                "channelIds": [channel.channel_id]
            }),
        );
        client
            .write_all(subscribe.as_slice())
            .await
            .expect("subscribe write");
        client.flush().await.expect("flush");
        let subscribed = read_tcp_envelope(&mut client).await.expect("subscribed");
        assert_eq!(subscribed.schema, "cc.data.subscribed.v1");

        let outcome = data_runtime
            .publish(
                &owner,
                channel.channel_id.as_str(),
                sdkwork_im_data_transfer::model::PublishRequest {
                    client_message_id: Some("tcp-1".into()),
                    delivery_class: None,
                    protocol: Some(sdkwork_im_data_transfer::model::DataTransportProtocol::Tcp),
                    priority: None,
                    content_type: Some("application/octet-stream".into()),
                    payload: b"tcp-frame".to_vec(),
                    ttl_ms: None,
                    exclude_device_id: None,
                },
            )
            .expect("publish");
        assert_eq!(outcome.message.seq, 1);

        let pushed = read_tcp_envelope(&mut client).await.expect("data frame");
        assert_eq!(pushed.schema, "cc.data.frame.v1");
        let payload: Value = serde_json::from_str(pushed.payload.as_str()).expect("frame json");
        assert_eq!(payload["type"], "data.frame");
        assert_eq!(payload["frame"]["messageId"], outcome.message.message_id);

        let large_payload = (0..300 * 1024)
            .map(|index| (index % 251) as u8)
            .collect::<Vec<u8>>();
        let large_outcome = data_runtime
            .publish(
                &owner,
                channel.channel_id.as_str(),
                sdkwork_im_data_transfer::model::PublishRequest {
                    client_message_id: Some("tcp-large-1".into()),
                    delivery_class: None,
                    protocol: Some(sdkwork_im_data_transfer::model::DataTransportProtocol::Tcp),
                    priority: None,
                    content_type: Some("application/octet-stream".into()),
                    payload: large_payload.clone(),
                    ttl_ms: None,
                    exclude_device_id: None,
                },
            )
            .expect("publish large");
        let expected_checksum =
            sdkwork_im_data_transfer::fragment::payload_checksum(large_payload.as_slice())
                .to_string();
        let mut assembled = Vec::with_capacity(large_payload.len());
        let mut expected_index = 0usize;
        let mut fragment_count = 0usize;
        loop {
            let fragment = read_tcp_envelope(&mut client).await.expect("fragment frame");
            assert_eq!(fragment.schema, "cc.data.fragment.v1");
            let body: Value =
                serde_json::from_str(fragment.payload.as_str()).expect("fragment json");
            assert_eq!(body["type"], "data.fragment");
            assert_eq!(body["messageId"], large_outcome.message.message_id);
            assert_eq!(body["clientMessageId"], "tcp-large-1");
            assert_eq!(body["totalBytes"], (large_payload.len() as u64).to_string());
            assert_eq!(body["checksum"], expected_checksum);
            let count = body["fragmentCount"].as_u64().expect("fragment count") as usize;
            let index = body["fragmentIndex"].as_u64().expect("fragment index") as usize;
            if fragment_count == 0 {
                fragment_count = count;
                assert_eq!(fragment_count, 3);
            }
            assert_eq!(count, fragment_count);
            assert_eq!(index, expected_index);
            expected_index += 1;
            let chunk = sdkwork_utils_rust::base64_decode(
                body["payload"].as_str().expect("fragment payload"),
            )
            .expect("fragment payload base64");
            assembled.extend_from_slice(chunk.as_slice());
            if expected_index == fragment_count {
                break;
            }
        }
        assert_eq!(assembled, large_payload);

        client.shutdown().await.expect("shutdown");
        server.abort();
    }
}
