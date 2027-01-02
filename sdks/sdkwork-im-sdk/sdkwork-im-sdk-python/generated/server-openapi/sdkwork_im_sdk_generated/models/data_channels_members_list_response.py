from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .data_member_list_data import DataMemberListData


@dataclass
class DataChannelsMembersListResponse:
    code: int
    data: Any
    trace_id: str
