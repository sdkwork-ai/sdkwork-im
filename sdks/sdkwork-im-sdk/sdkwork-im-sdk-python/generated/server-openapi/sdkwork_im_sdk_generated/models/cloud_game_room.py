from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudGameRoom:
    room_id: str
    conversation_id: str
    game_id: str
    name: str
    status: str
    member_count: str
    max_members: str
    metadata: Dict[str, Any]
    created_at: str
    updated_at: str
    owner_user_id: Optional[str] = None
    dissolved_at: Optional[str] = None
