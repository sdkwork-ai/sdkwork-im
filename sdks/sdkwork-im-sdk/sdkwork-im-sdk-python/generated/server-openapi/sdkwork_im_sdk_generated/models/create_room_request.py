from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CreateRoomRequest:
    room_id: str
    room_kind: str
    conversation_id: Optional[str] = None
    max_members: Optional[int] = None
