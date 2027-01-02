from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class DataChannelView:
    channel_id: str
    tenant_id: str
    organization_id: str
    mode: str
    delivery_class: str
    allowed_protocols: List[str]
    max_members: int
    max_payload_bytes: str
    ttl_ms: str
    max_retained_messages: int
    created_by: str
    created_at_ms: str
    updated_at_ms: str
    name: Optional[str] = None
    metadata: Optional[Dict[str, str]] = None
