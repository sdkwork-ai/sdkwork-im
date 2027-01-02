from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .data_message_view import DataMessageView
    from .data_page_info import DataPageInfo


@dataclass
class DataMessageListData:
    channel_id: str
    items: List[DataMessageView]
    page_info: DataPageInfo
    trimmed_through_seq: str
    acked_seq: str
