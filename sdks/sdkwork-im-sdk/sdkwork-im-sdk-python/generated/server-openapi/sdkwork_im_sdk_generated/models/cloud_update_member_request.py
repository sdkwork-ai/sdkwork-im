from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudUpdateMemberRequest:
    role: Optional[str] = None
    nickname: Optional[str] = None
    muted_until: Optional[str] = None
