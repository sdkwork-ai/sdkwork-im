from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .cloud_environment import CloudEnvironment
    from .page_info import PageInfo


@dataclass
class CloudBackendEnvironmentsListResponse:
    code: int
    data: Any
    trace_id: str
