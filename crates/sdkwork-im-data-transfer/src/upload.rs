use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::error::{DataTransferError, DataTransferResult};
use crate::fragment::{DataFragment, FragmentReassembler};

const MAX_UPLOAD_ID_BYTES: usize = 128;
const MAX_METADATA_FINGERPRINT_BYTES: usize = 4_096;

struct PendingUploadMetadata {
    fingerprint: String,
    last_activity: Instant,
}

/// Bounded, per-link reassembler for chunked client publishes. Each upload is
/// identified by `uploadId`, validated against a stable metadata fingerprint,
/// and reassembled with the same checksum/length checks used for wire fragments.
pub struct PublishUploadAssembler {
    fragments: FragmentReassembler,
    metadata: HashMap<String, PendingUploadMetadata>,
    max_uploads: usize,
    timeout: Duration,
}

impl PublishUploadAssembler {
    pub fn new(
        max_uploads: usize,
        max_chunk_bytes: usize,
        max_total_bytes: usize,
        timeout: Duration,
    ) -> Self {
        Self {
            fragments: FragmentReassembler::new(
                max_uploads.max(1),
                max_chunk_bytes.max(1),
                max_total_bytes.max(1),
                timeout,
            ),
            metadata: HashMap::new(),
            max_uploads: max_uploads.max(1),
            timeout,
        }
    }

    pub fn pending_upload_count(&self) -> usize {
        self.metadata.len()
    }

    pub fn ingest(
        &mut self,
        upload_id: &str,
        fingerprint: &str,
        mut fragment: DataFragment,
    ) -> DataTransferResult<Option<Vec<u8>>> {
        let id = upload_id.trim();
        if id.is_empty() || id.len() > MAX_UPLOAD_ID_BYTES {
            return Err(DataTransferError::InvalidRequest(format!(
                "uploadId must contain 1 to {MAX_UPLOAD_ID_BYTES} bytes"
            )));
        }
        if id.chars().any(char::is_control) {
            return Err(DataTransferError::InvalidRequest(
                "uploadId must not contain control characters".into(),
            ));
        }
        if fingerprint.is_empty() || fingerprint.len() > MAX_METADATA_FINGERPRINT_BYTES {
            return Err(DataTransferError::InvalidRequest(
                "upload metadata fingerprint is invalid".into(),
            ));
        }
        fragment.message_id = id.to_owned();
        let now = Instant::now();
        self.evict_expired(now);
        if let Some(existing) = self.metadata.get_mut(id) {
            if existing.fingerprint != fingerprint {
                self.metadata.remove(id);
                self.fragments.discard(id);
                return Err(DataTransferError::FragmentError(
                    "publish chunk metadata mismatch".into(),
                ));
            }
            existing.last_activity = now;
        } else {
            if self.metadata.len() >= self.max_uploads {
                self.evict_oldest();
            }
            self.metadata.insert(
                id.to_owned(),
                PendingUploadMetadata {
                    fingerprint: fingerprint.to_owned(),
                    last_activity: now,
                },
            );
        }
        match self.fragments.ingest(fragment) {
            Ok(Some(payload)) => {
                self.metadata.remove(id);
                Ok(Some(payload))
            }
            Ok(None) => Ok(None),
            Err(error) => {
                self.metadata.remove(id);
                self.fragments.discard(id);
                Err(error)
            }
        }
    }

    fn evict_expired(&mut self, now: Instant) {
        let expired: Vec<String> = self
            .metadata
            .iter()
            .filter(|(_, pending)| now.duration_since(pending.last_activity) >= self.timeout)
            .map(|(id, _)| id.clone())
            .collect();
        for id in expired {
            self.metadata.remove(id.as_str());
            self.fragments.discard(id.as_str());
        }
    }

    fn evict_oldest(&mut self) {
        let oldest = self
            .metadata
            .iter()
            .min_by_key(|(_, pending)| pending.last_activity)
            .map(|(id, _)| id.clone());
        if let Some(id) = oldest {
            self.metadata.remove(id.as_str());
            self.fragments.discard(id.as_str());
        }
    }
}
