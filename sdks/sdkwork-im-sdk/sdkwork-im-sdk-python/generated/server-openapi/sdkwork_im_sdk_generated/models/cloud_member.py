from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudMember:
    conversation_id: str
    user_id: str
    role: str
    state: str
    nickname: Optional[str] = None
    muted_until: Optional[str] = None
    joined_at: Optional[str] = None
