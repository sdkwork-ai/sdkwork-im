from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .cloud_usage_summary import CloudUsageSummary


@dataclass
class CloudBackendUsageRetrieveResponse:
    code: int
    data: Any
    trace_id: str
