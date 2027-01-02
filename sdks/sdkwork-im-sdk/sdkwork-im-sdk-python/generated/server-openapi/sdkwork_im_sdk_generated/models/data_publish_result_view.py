from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .data_message_view import DataMessageView


@dataclass
class DataPublishResultView:
    duplicate: bool
    delivered_links: str
    dropped_links: str
    message: DataMessageView
