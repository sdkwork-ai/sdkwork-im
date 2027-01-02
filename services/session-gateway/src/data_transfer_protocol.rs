use std::sync::Arc;

use im_app_context::AppContext;
use sdkwork_im_data_transfer::error::DataTransferError;
use sdkwork_im_data_transfer::fragment::DataFragment;
use sdkwork_im_data_transfer::model::{
    DataCaller, DataDeliveryTier, DataTransportProtocol, PublishRequest,
};
use sdkwork_im_data_transfer::wire::{
    CCP_DATA_ACKED_SCHEMA, CCP_DATA_ACK_SCHEMA, CCP_DATA_ERROR_SCHEMA, CCP_DATA_FRAGMENT_SCHEMA,
    CCP_DATA_PUBLISH_CHUNK_ACK_SCHEMA, CCP_DATA_PUBLISH_CHUNK_SCHEMA, CCP_DATA_PUBLISHED_SCHEMA,
    CCP_DATA_PUBLISH_SCHEMA, CCP_DATA_PULL_SCHEMA, CCP_DATA_SUBSCRIBED_SCHEMA,
    CCP_DATA_SUBSCRIBE_SCHEMA, CCP_DATA_WINDOW_SCHEMA, DataAckPayload, DataAckedPayload,
    DataErrorPayload, DataFramePayload, DataPullPayload, DataPublishChunkAckPayload,
    DataPublishChunkPayload, DataPublishPayload, DataPublishedPayload, DataSubscribePayload,
    DataSubscribedPayload, DataWindowPayload, build_fragment_view, decode_base64_payload,
};
use sdkwork_im_data_transfer::{DataLinkRegistration, DataTransferRuntime};
use serde_json::Value;

/// Upper bound for one `data.window` CCP payload so a stream pull never exceeds
/// WebSocket/TCP/QUIC frame limits. Larger messages must be pulled over HTTP.
pub(crate) const STREAM_PULL_WINDOW_BYTE_BUDGET: usize = 192 * 1024;
/// UDP datagram responses must stay below the 64 KiB datagram ceiling.
pub(crate) const UDP_PULL_WINDOW_BYTE_BUDGET: usize = 48 * 1024;

pub(crate) fn data_caller_from_auth(auth: &AppContext, device_id: Option<&str>) -> DataCaller {
    let mut caller = DataCaller::new(
        auth.tenant_id.clone(),
        auth.organization_id.clone(),
        auth.actor_id.clone(),
        auth.actor_kind.clone(),
    );
    let effective_device = device_id.or(auth.device_id.as_deref());
    if let Some(device_id) = effective_device {
        caller = caller.with_device(device_id);
    }
    if let Some(session_id) = auth.session_id.as_deref() {
        caller = caller.with_session(session_id);
    }
    caller
}

pub(crate) fn data_command_kind(frame_type: &str) -> Option<(&'static str, &'static str)> {
    match frame_type {
        "data.subscribe" => Some(("cmd", CCP_DATA_SUBSCRIBE_SCHEMA)),
        "data.publish" => Some(("cmd", CCP_DATA_PUBLISH_SCHEMA)),
        "data.publish.chunk" => Some(("cmd", CCP_DATA_PUBLISH_CHUNK_SCHEMA)),
        "data.pull" => Some(("cmd", CCP_DATA_PULL_SCHEMA)),
        "data.ack" => Some(("ack", CCP_DATA_ACK_SCHEMA)),
        _ => None,
    }
}

/// Executes one data command received from a connected stream link. Returns
/// the CCP response `(kind, schema, payload)` ready to be written back.
pub(crate) fn execute_stream_data_command(
    data_transfer: &Arc<DataTransferRuntime>,
    data_link: &DataLinkRegistration,
    caller: &DataCaller,
    device_id: &str,
    frame_type: &str,
    raw_payload: &Value,
) -> Option<(&'static str, &'static str, Value)> {
    execute_stream_data_command_with_budget(
        data_transfer,
        data_link,
        caller,
        device_id,
        frame_type,
        raw_payload,
        STREAM_PULL_WINDOW_BYTE_BUDGET,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn execute_stream_data_command_with_budget(
    data_transfer: &Arc<DataTransferRuntime>,
    data_link: &DataLinkRegistration,
    caller: &DataCaller,
    device_id: &str,
    frame_type: &str,
    raw_payload: &Value,
    pull_window_byte_budget: usize,
) -> Option<(&'static str, &'static str, Value)> {
    let (_, _) = data_command_kind(frame_type)?;
    let response = execute_command_inner(
        data_transfer,
        data_link,
        caller,
        device_id,
        frame_type,
        raw_payload,
        pull_window_byte_budget,
    );
    Some(match response {
        Ok((kind, schema, payload)) => (kind, schema, payload),
        Err(error) => {
            let payload = DataErrorPayload::from_error(&error);
            let value = serde_json::to_value(payload).unwrap_or_else(|_| {
                serde_json::json!({
                    "type": "error",
                    "code": error.code(),
                    "message": error.to_string()
                })
            });
            ("error", CCP_DATA_ERROR_SCHEMA, value)
        }
    })
}

fn execute_command_inner(
    data_transfer: &Arc<DataTransferRuntime>,
    data_link: &DataLinkRegistration,
    caller: &DataCaller,
    device_id: &str,
    frame_type: &str,
    raw_payload: &Value,
    pull_window_byte_budget: usize,
) -> Result<(&'static str, &'static str, Value), DataTransferError> {
    match frame_type {
        "data.subscribe" => {
            let payload: DataSubscribePayload = serde_json::from_value(raw_payload.clone())
                .map_err(|error| {
                    DataTransferError::InvalidRequest(format!(
                        "invalid data.subscribe payload: {error}"
                    ))
                })?;
            let views =
                data_transfer.refresh_link_subscriptions(data_link, &payload.channel_ids)?;
            let payload = DataSubscribedPayload::new(views);
            let value = serde_json::to_value(payload).map_err(|error| {
                DataTransferError::Internal(format!("serialize data.subscribed failed: {error}"))
            })?;
            Ok(("evt", CCP_DATA_SUBSCRIBED_SCHEMA, value))
        }
        "data.publish" => {
            let payload: DataPublishPayload = serde_json::from_value(raw_payload.clone())
                .map_err(|error| {
                    DataTransferError::InvalidRequest(format!(
                        "invalid data.publish payload: {error}"
                    ))
                })?;
            let channel_id = payload.channel_id.clone();
            let mut request = payload.into_domain()?;
            if request.exclude_device_id.is_none() {
                request.exclude_device_id = Some(device_id.to_owned());
            }
            let outcome = data_transfer.publish(caller, channel_id.as_str(), request)?;
            let payload = DataPublishedPayload::new(
                &outcome.message,
                outcome.duplicate,
                outcome.delivered_links,
                outcome.dropped_links,
            );
            let value = serde_json::to_value(payload).map_err(|error| {
                DataTransferError::Internal(format!("serialize data.published failed: {error}"))
            })?;
            Ok(("evt", CCP_DATA_PUBLISHED_SCHEMA, value))
        }
        "data.publish.chunk" => {
            let chunk: DataPublishChunkPayload = serde_json::from_value(raw_payload.clone())
                .map_err(|error| {
                    DataTransferError::InvalidRequest(format!(
                        "invalid data.publish.chunk payload: {error}"
                    ))
                })?;
            if chunk.chunk_count == 0 || chunk.chunk_index >= chunk.chunk_count {
                return Err(DataTransferError::InvalidRequest(
                    "chunkIndex must be less than chunkCount".into(),
                ));
            }
            let total_bytes = usize::try_from(chunk.total_bytes).map_err(|_| {
                DataTransferError::InvalidRequest("totalBytes overflow".into())
            })?;
            let max_payload_cap = data_transfer.config().max_payload_bytes_cap;
            if total_bytes == 0 || total_bytes > max_payload_cap {
                return Err(DataTransferError::PayloadTooLarge {
                    max: max_payload_cap,
                    actual: total_bytes,
                });
            }
            let chunk_payload = decode_base64_payload(chunk.payload.as_str())?;
            if chunk_payload.is_empty() {
                return Err(DataTransferError::InvalidRequest(
                    "chunk payload must not be empty".into(),
                ));
            }
            let fingerprint = chunk.metadata_fingerprint()?;
            let fragment = DataFragment {
                message_id: chunk.upload_id.clone(),
                fragment_index: chunk.chunk_index,
                fragment_count: chunk.chunk_count,
                total_bytes,
                checksum: chunk.checksum,
                payload: chunk_payload,
            };
            let assembled = data_link.ingest_publish_chunk(
                chunk.upload_id.as_str(),
                fingerprint.as_str(),
                fragment,
            )?;
            match assembled {
                Some(payload) => {
                    let delivery_class = match chunk.delivery_class.as_deref() {
                        Some(value) => Some(DataDeliveryTier::parse(value)?),
                        None => None,
                    };
                    let protocol = match chunk.protocol.as_deref() {
                        Some(value) => Some(DataTransportProtocol::parse(value)?),
                        None => None,
                    };
                    let mut request = PublishRequest {
                        client_message_id: chunk.client_message_id.clone(),
                        delivery_class,
                        protocol,
                        priority: chunk.priority,
                        content_type: chunk.content_type.clone(),
                        payload,
                        ttl_ms: chunk.ttl_ms,
                        exclude_device_id: chunk.exclude_device_id.clone(),
                    };
                    if request.exclude_device_id.is_none() {
                        request.exclude_device_id = Some(device_id.to_owned());
                    }
                    let outcome =
                        data_transfer.publish(caller, chunk.channel_id.as_str(), request)?;
                    let payload = DataPublishedPayload::new_compact(
                        &outcome.message,
                        outcome.duplicate,
                        outcome.delivered_links,
                        outcome.dropped_links,
                    );
                    let value = serde_json::to_value(payload).map_err(|error| {
                        DataTransferError::Internal(format!(
                            "serialize data.published failed: {error}"
                        ))
                    })?;
                    Ok(("evt", CCP_DATA_PUBLISHED_SCHEMA, value))
                }
                None => {
                    let payload = DataPublishChunkAckPayload {
                        frame_type: "data.publish.chunk_ack".into(),
                        upload_id: chunk.upload_id,
                        chunk_index: chunk.chunk_index,
                        chunk_count: chunk.chunk_count,
                    };
                    let value = serde_json::to_value(payload).map_err(|error| {
                        DataTransferError::Internal(format!(
                            "serialize data.publish.chunk_ack failed: {error}"
                        ))
                    })?;
                    Ok(("evt", CCP_DATA_PUBLISH_CHUNK_ACK_SCHEMA, value))
                }
            }
        }
        "data.pull" => {
            let payload: DataPullPayload =
                serde_json::from_value(raw_payload.clone()).map_err(|error| {
                    DataTransferError::InvalidRequest(format!(
                        "invalid data.pull payload: {error}"
                    ))
                })?;
            let outcome = data_transfer.pull_messages_with_budget(
                caller,
                payload.channel_id.as_str(),
                payload.after_seq,
                payload.limit.map(|value| value as usize),
                Some(pull_window_byte_budget),
            )?;
            let payload = DataWindowPayload::new(outcome);
            let value = serde_json::to_value(payload).map_err(|error| {
                DataTransferError::Internal(format!("serialize data.window failed: {error}"))
            })?;
            Ok(("evt", CCP_DATA_WINDOW_SCHEMA, value))
        }
        "data.ack" => {
            let payload: DataAckPayload =
                serde_json::from_value(raw_payload.clone()).map_err(|error| {
                    DataTransferError::InvalidRequest(format!(
                        "invalid data.ack payload: {error}"
                    ))
                })?;
            let (acked_seq, trimmed_through_seq) =
                data_transfer.ack(caller, payload.channel_id.as_str(), payload.acked_seq)?;
            let payload = DataAckedPayload {
                frame_type: "data.acked".into(),
                channel_id: payload.channel_id,
                acked_seq,
                trimmed_through_seq,
            };
            let value = serde_json::to_value(payload).map_err(|error| {
                DataTransferError::Internal(format!("serialize data.acked failed: {error}"))
            })?;
            Ok(("ack", CCP_DATA_ACKED_SCHEMA, value))
        }
        other => Err(DataTransferError::InvalidRequest(format!(
            "unsupported data command: {other}"
        ))),
    }
}

pub(crate) const STREAM_DATA_FRAGMENT_PAYLOAD_BYTES: usize = 128 * 1024;

pub(crate) fn data_frame_payload(delivery: &sdkwork_im_data_transfer::DataDelivery) -> Value {
    match serde_json::to_value(DataFramePayload::new(delivery)) {
        Ok(value) => value,
        Err(error) => serde_json::json!({
            "type": "error",
            "code": "data_serialize_failed",
            "message": error.to_string()
        }),
    }
}

/// Builds one or more CCP event payloads for pushing a data delivery over a
/// stream transport (WebSocket/TCP/QUIC). Payloads larger than the stream
/// fragment threshold use `data.fragment` frames so neither the server frame
/// codec nor client WebSocket message limits are exceeded.
pub(crate) fn data_stream_events(
    delivery: &sdkwork_im_data_transfer::DataDelivery,
) -> Vec<(&'static str, Value)> {
    let message = delivery.message.as_ref();
    if message.payload.len() <= STREAM_DATA_FRAGMENT_PAYLOAD_BYTES {
        return vec![(data_frame_schema(), data_frame_payload(delivery))];
    }
    let chunk_size = STREAM_DATA_FRAGMENT_PAYLOAD_BYTES;
    let fragment_count = message.payload.len().div_ceil(chunk_size);
    message
        .payload
        .chunks(chunk_size)
        .enumerate()
        .map(|(index, chunk)| {
            let fragment = build_fragment_view(
                message,
                delivery.channel_mode,
                index,
                fragment_count,
                chunk,
            );
            let value = serde_json::to_value(fragment).unwrap_or_else(|error| {
                serde_json::json!({
                    "type": "error",
                    "code": "data_serialize_failed",
                    "message": error.to_string()
                })
            });
            (CCP_DATA_FRAGMENT_SCHEMA, value)
        })
        .collect()
}

pub(crate) fn data_error_payload(error: &DataTransferError) -> Value {
    serde_json::to_value(DataErrorPayload::from_error(error)).unwrap_or_else(|_| {
        serde_json::json!({
            "type": "error",
            "code": error.code(),
            "message": error.to_string()
        })
    })
}

pub(crate) fn data_frame_schema() -> &'static str {
    "cc.data.frame.v1"
}
