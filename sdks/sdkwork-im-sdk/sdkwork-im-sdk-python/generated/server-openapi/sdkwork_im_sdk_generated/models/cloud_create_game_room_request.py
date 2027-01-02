from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudCreateGameRoomRequest:
    game_id: str
    name: str
    owner_user_id: str
    member_user_ids: Optional[List[str]] = None
    max_members: Optional[str] = None
    metadata: Optional[Dict[str, Any]] = None
