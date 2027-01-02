from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class UpdateDataChannelRequest:
    name: Optional[str] = None
    delivery_class: Optional[str] = None
    allowed_protocols: Optional[List[str]] = None
    ttl_ms: Optional[str] = None
    max_retained_messages: Optional[int] = None
    metadata: Optional[Dict[str, str]] = None
