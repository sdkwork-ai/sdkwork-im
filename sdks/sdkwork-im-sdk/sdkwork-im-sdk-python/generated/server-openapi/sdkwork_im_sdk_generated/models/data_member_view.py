from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class DataMemberView:
    channel_id: str
    principal_id: str
    principal_kind: str
    role: str
    joined_at_ms: str
