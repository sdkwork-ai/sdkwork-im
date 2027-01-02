from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .data_publish_result_view import DataPublishResultView


@dataclass
class DataChannelsMessagesCreateResponse201:
    code: int
    data: Any
    trace_id: str
