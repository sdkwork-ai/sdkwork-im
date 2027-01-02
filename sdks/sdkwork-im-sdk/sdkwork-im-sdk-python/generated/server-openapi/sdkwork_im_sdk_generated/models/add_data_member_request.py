from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class AddDataMemberRequest:
    principal_id: str
    principal_kind: Optional[str] = None
    role: Optional[str] = None
