from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudSyncEvent:
    event_seq: str
    event_type: str
    payload: Dict[str, Any]
    created_at: str
    conversation_id: Optional[str] = None
    message_id: Optional[str] = None
