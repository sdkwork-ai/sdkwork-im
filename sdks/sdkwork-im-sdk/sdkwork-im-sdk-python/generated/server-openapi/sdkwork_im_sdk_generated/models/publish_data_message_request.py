from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class PublishDataMessageRequest:
    payload: str
    client_message_id: Optional[str] = None
    delivery_class: Optional[str] = None
    protocol: Optional[str] = None
    priority: Optional[int] = None
    content_type: Optional[str] = None
    ttl_ms: Optional[str] = None
    exclude_device_id: Optional[str] = None
