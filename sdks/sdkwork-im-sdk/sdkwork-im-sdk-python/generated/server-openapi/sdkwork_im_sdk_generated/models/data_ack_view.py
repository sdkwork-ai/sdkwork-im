from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class DataAckView:
    channel_id: str
    acked_seq: str
    trimmed_through_seq: str
