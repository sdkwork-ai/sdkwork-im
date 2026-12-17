from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .cloud_device import CloudDevice
    from .page_info import PageInfo


@dataclass
class CloudClientMeDevicesListResponse:
    code: int
    data: Any
    trace_id: str
