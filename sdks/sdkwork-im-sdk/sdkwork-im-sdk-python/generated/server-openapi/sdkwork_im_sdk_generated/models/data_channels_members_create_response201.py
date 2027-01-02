from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .data_member_view import DataMemberView


@dataclass
class DataChannelsMembersCreateResponse201:
    code: int
    data: Any
    trace_id: str
