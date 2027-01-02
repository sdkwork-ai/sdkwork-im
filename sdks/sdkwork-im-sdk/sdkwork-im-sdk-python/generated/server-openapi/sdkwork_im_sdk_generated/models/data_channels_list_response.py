from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .data_channel_list_data import DataChannelListData


@dataclass
class DataChannelsListResponse:
    code: int
    data: Any
    trace_id: str
