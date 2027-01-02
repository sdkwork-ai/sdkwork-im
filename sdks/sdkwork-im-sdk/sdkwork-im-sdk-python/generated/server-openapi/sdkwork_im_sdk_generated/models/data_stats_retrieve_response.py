from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .data_transfer_stats_view import DataTransferStatsView


@dataclass
class DataStatsRetrieveResponse:
    code: int
    data: Any
    trace_id: str
