from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudUpdateGameRoomRequest:
    name: Optional[str] = None
    max_members: Optional[str] = None
    metadata: Optional[Dict[str, Any]] = None
