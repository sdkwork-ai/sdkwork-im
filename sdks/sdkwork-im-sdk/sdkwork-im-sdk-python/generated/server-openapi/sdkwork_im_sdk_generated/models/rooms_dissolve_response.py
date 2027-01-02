from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .room_dissolve_result import RoomDissolveResult


@dataclass
class RoomsDissolveResponse:
    code: int
    data: Any
    trace_id: str
