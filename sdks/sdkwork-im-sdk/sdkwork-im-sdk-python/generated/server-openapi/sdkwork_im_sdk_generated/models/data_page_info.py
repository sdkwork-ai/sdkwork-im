from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class DataPageInfo:
    mode: str
    has_more: bool
    next_cursor: Optional[str] = None
