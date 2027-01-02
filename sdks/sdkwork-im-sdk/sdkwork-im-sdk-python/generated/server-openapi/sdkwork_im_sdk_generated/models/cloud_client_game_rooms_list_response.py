from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .cloud_game_room import CloudGameRoom
    from .page_info import PageInfo


@dataclass
class CloudClientGameRoomsListResponse:
    code: int
    data: Any
    trace_id: str
