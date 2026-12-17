from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .cloud_message import CloudMessage


@dataclass
class CloudClientMessagesCreateResponse201:
    code: int
    data: Any
    trace_id: str
