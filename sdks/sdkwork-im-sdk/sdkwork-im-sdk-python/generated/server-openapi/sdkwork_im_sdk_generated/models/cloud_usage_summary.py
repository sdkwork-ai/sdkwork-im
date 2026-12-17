from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .cloud_usage_metric import CloudUsageMetric


@dataclass
class CloudUsageSummary:
    period: str
    metrics: List[CloudUsageMetric]
