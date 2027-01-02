use std::collections::HashMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::error::{DataTransferError, DataTransferResult};

/// Stable FNV-1a checksum used to detect fragmented payload corruption without
/// pulling in a cryptographic dependency on the datagram hot path.
pub fn payload_checksum(payload: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in payload {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataFragment {
    pub message_id: String,
    pub fragment_index: u32,
    pub fragment_count: u32,
    pub total_bytes: usize,
    pub checksum: u64,
    pub payload: Vec<u8>,
}

/// Splits a payload into bounded fragments suitable for UDP datagrams or small
/// transport frames. The fragment payload must be non-empty and the resulting
/// fragment count must stay within `max_fragments`.
pub fn fragment_payload(
    message_id: &str,
    payload: &[u8],
    max_fragment_payload_bytes: usize,
    max_fragments: usize,
) -> DataTransferResult<Vec<DataFragment>> {
    if message_id.trim().is_empty() {
        return Err(DataTransferError::InvalidRequest(
            "fragment message id must not be empty".into(),
        ));
    }
    if payload.is_empty() {
        return Err(DataTransferError::InvalidRequest(
            "fragment payload must not be empty".into(),
        ));
    }
    if max_fragment_payload_bytes == 0 {
        return Err(DataTransferError::InvalidRequest(
            "fragment payload limit must be greater than zero".into(),
        ));
    }
    let chunks = payload.chunks(max_fragment_payload_bytes);
    let fragment_count = chunks.len();
    if fragment_count > max_fragments {
        return Err(DataTransferError::PayloadTooLarge {
            max: max_fragment_payload_bytes.saturating_mul(max_fragments),
            actual: payload.len(),
        });
    }
    let fragment_count_u32 = u32::try_from(fragment_count)
        .map_err(|_| DataTransferError::FragmentError("fragment count overflow".into()))?;
    let checksum = payload_checksum(payload);
    let total_bytes = payload.len();
    let fragments = payload
        .chunks(max_fragment_payload_bytes)
        .enumerate()
        .map(|(index, chunk)| DataFragment {
            message_id: message_id.to_owned(),
            fragment_index: index as u32,
            fragment_count: fragment_count_u32,
            total_bytes,
            checksum,
            payload: chunk.to_vec(),
        })
        .collect();
    Ok(fragments)
}

struct PendingMessage {
    created_at: Instant,
    expires_at: Instant,
    fragment_count: u32,
    total_bytes: usize,
    checksum: u64,
    received: HashMap<u32, Vec<u8>>,
    received_bytes: usize,
}

/// Bounded fragment reassembly buffer with per-message timeout and global
/// memory budget so a malicious or lossy peer cannot exhaust server memory.
pub struct FragmentReassembler {
    pending: HashMap<String, PendingMessage>,
    max_pending_messages: usize,
    max_pending_bytes: usize,
    max_pending_byte_budget: usize,
    message_timeout: Duration,
    current_bytes: usize,
}

impl FragmentReassembler {
    pub fn new(
        max_pending_messages: usize,
        max_pending_bytes: usize,
        max_pending_byte_budget: usize,
        message_timeout: Duration,
    ) -> Self {
        Self {
            pending: HashMap::new(),
            max_pending_messages: max_pending_messages.max(1),
            max_pending_bytes: max_pending_bytes.max(1),
            max_pending_byte_budget: max_pending_byte_budget.max(1),
            message_timeout,
            current_bytes: 0,
        }
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    pub fn pending_bytes(&self) -> usize {
        self.current_bytes
    }

    /// Evicts timed-out partial messages. Called by datagram handlers on every
    /// ingest so cleanup does not require a background timer.
    pub fn evict_expired(&mut self) {
        let now = Instant::now();
        let expired_ids: Vec<String> = self
            .pending
            .iter()
            .filter(|(_, pending)| pending.expires_at <= now)
            .map(|(message_id, _)| message_id.clone())
            .collect();
        for message_id in expired_ids {
            if let Some(pending) = self.pending.remove(&message_id) {
                self.current_bytes = self.current_bytes.saturating_sub(pending.received_bytes);
            }
        }
    }

    /// Drops one pending message and returns its reserved bytes to the budget.
    pub fn discard(&mut self, message_id: &str) {
        if let Some(pending) = self.pending.remove(message_id) {
            self.current_bytes = self.current_bytes.saturating_sub(pending.received_bytes);
        }
    }

    pub fn ingest(&mut self, fragment: DataFragment) -> DataTransferResult<Option<Vec<u8>>> {
        self.evict_expired();
        if fragment.message_id.trim().is_empty() {
            return Err(DataTransferError::FragmentError(
                "fragment message id must not be empty".into(),
            ));
        }
        if fragment.fragment_count == 0 || fragment.fragment_index >= fragment.fragment_count {
            return Err(DataTransferError::FragmentError(
                "fragment index is outside fragment count".into(),
            ));
        }
        if fragment.payload.is_empty() || fragment.total_bytes == 0 {
            return Err(DataTransferError::FragmentError(
                "fragment payload must not be empty".into(),
            ));
        }
        if fragment.payload.len() > self.max_pending_bytes {
            return Err(DataTransferError::FragmentError(
                "fragment payload exceeds reassembly budget".into(),
            ));
        }
        if fragment.fragment_count == 1 {
            if fragment.payload.len() != fragment.total_bytes {
                return Err(DataTransferError::FragmentError(
                    "single fragment total bytes mismatch".into(),
                ));
            }
            if payload_checksum(fragment.payload.as_slice()) != fragment.checksum {
                return Err(DataTransferError::FragmentError(
                    "fragment checksum mismatch".into(),
                ));
            }
            return Ok(Some(fragment.payload));
        }

        let now = Instant::now();
        if !self.pending.contains_key(fragment.message_id.as_str()) {
            if self.pending.len() >= self.max_pending_messages {
                self.evict_oldest();
            }
            while self.current_bytes + fragment.total_bytes > self.max_pending_byte_budget
                && !self.pending.is_empty()
            {
                self.evict_oldest();
            }
            self.pending.insert(
                fragment.message_id.clone(),
                PendingMessage {
                    created_at: now,
                    expires_at: now + self.message_timeout,
                    fragment_count: fragment.fragment_count,
                    total_bytes: fragment.total_bytes,
                    checksum: fragment.checksum,
                    received: HashMap::new(),
                    received_bytes: 0,
                },
            );
        }

        let Some(pending) = self.pending.get_mut(fragment.message_id.as_str()) else {
            return Err(DataTransferError::FragmentError(
                "fragment pending entry missing".into(),
            ));
        };
        if pending.fragment_count != fragment.fragment_count
            || pending.total_bytes != fragment.total_bytes
            || pending.checksum != fragment.checksum
        {
            if let Some(removed) = self.pending.remove(fragment.message_id.as_str()) {
                self.current_bytes = self.current_bytes.saturating_sub(removed.received_bytes);
            }
            return Err(DataTransferError::FragmentError(
                "fragment metadata mismatch".into(),
            ));
        }
        if pending.received.contains_key(&fragment.fragment_index) {
            return Ok(None);
        }
        if pending.received_bytes + fragment.payload.len() > pending.total_bytes {
            if let Some(removed) = self.pending.remove(fragment.message_id.as_str()) {
                self.current_bytes = self.current_bytes.saturating_sub(removed.received_bytes);
            }
            return Err(DataTransferError::FragmentError(
                "fragment payload exceeds declared total bytes".into(),
            ));
        }
        let fragment_bytes = fragment.payload.len();
        pending.received_bytes += fragment_bytes;
        pending
            .received
            .insert(fragment.fragment_index, fragment.payload);
        self.current_bytes = self.current_bytes.saturating_add(fragment_bytes);
        let received_count = pending.received.len();
        let fragment_count = pending.fragment_count;
        if received_count < fragment_count as usize {
            return Ok(None);
        }

        let Some(completed) = self.pending.remove(fragment.message_id.as_str()) else {
            return Err(DataTransferError::FragmentError(
                "fragment completion race".into(),
            ));
        };
        self.current_bytes = self.current_bytes.saturating_sub(completed.received_bytes);
        let mut ordered = Vec::new();
        ordered.resize(completed.fragment_count as usize, Vec::new());
        let received_bytes = completed.received_bytes;
        let total_bytes = completed.total_bytes;
        let checksum = completed.checksum;
        for (index, chunk) in completed.received {
            let slot = usize::try_from(index).map_err(|_| {
                DataTransferError::FragmentError("fragment index overflow".into())
            })?;
            if let Some(target) = ordered.get_mut(slot) {
                *target = chunk;
            }
        }
        if received_bytes != total_bytes {
            return Err(DataTransferError::FragmentError(
                "reassembled payload length mismatch".into(),
            ));
        }
        let mut payload = Vec::with_capacity(total_bytes);
        for chunk in ordered {
            payload.extend_from_slice(chunk.as_slice());
        }
        if payload.len() != total_bytes {
            return Err(DataTransferError::FragmentError(
                "reassembled payload length mismatch".into(),
            ));
        }
        if payload_checksum(payload.as_slice()) != checksum {
            return Err(DataTransferError::FragmentError(
                "reassembled payload checksum mismatch".into(),
            ));
        }
        Ok(Some(payload))
    }

    fn evict_oldest(&mut self) {
        let Some(oldest_key) = self
            .pending
            .iter()
            .min_by_key(|(_, pending)| pending.created_at)
            .map(|(message_id, _)| message_id.clone())
        else {
            return;
        };
        if let Some(removed) = self.pending.remove(oldest_key.as_str()) {
            self.current_bytes = self.current_bytes.saturating_sub(removed.received_bytes);
        }
    }
}
