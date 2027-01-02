from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .data_member_view import DataMemberView
    from .data_page_info import DataPageInfo


@dataclass
class DataMemberListData:
    items: List[DataMemberView]
    page_info: DataPageInfo
