from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CreateDataChannelRequest:
    name: Optional[str] = None
    mode: Optional[str] = None
    delivery_class: Optional[str] = None
    allowed_protocols: Optional[List[str]] = None
    direct_peer_principal_id: Optional[str] = None
    direct_peer_principal_kind: Optional[str] = None
    max_members: Optional[int] = None
    max_payload_bytes: Optional[str] = None
    ttl_ms: Optional[str] = None
    max_retained_messages: Optional[int] = None
    metadata: Optional[Dict[str, str]] = None
