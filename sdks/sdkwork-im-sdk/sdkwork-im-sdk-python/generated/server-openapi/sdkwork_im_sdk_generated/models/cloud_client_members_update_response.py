from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .cloud_member import CloudMember


@dataclass
class CloudClientMembersUpdateResponse:
    code: int
    data: Any
    trace_id: str
