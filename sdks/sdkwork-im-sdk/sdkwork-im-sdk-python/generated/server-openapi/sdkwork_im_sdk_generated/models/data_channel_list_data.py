from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .data_channel_view import DataChannelView
    from .data_page_info import DataPageInfo


@dataclass
class DataChannelListData:
    items: List[DataChannelView]
    page_info: DataPageInfo
