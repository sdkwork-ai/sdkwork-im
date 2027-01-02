from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class DataMessageView:
    message_id: str
    channel_id: str
    seq: str
    sender_principal_id: str
    sender_principal_kind: str
    delivery_class: str
    protocol: str
    priority: int
    content_type: str
    payload: str
    payload_bytes: str
    created_at_ms: str
    checksum: str
    sender_device_id: Optional[str] = None
    client_message_id: Optional[str] = None
    expires_at_ms: Optional[str] = None
