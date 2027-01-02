from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any, Literal


@dataclass
class RoomDissolveResult:
    room_id: str
    conversation_id: str
    accepted: Literal[True]
    status: str
    event_id: str
    archived_at: str
