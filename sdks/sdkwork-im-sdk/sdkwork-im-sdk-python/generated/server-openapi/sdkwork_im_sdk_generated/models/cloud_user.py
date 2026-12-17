from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudUser:
    user_id: str
    nickname: str
    gender: str
    profile: Dict[str, Any]
    custom_fields: Dict[str, Any]
    tags: List[str]
    status: str
    created_at: str
    updated_at: str
    avatar_url: Optional[str] = None
    platform_user_id: Optional[str] = None
    last_active_at: Optional[str] = None
    deactivated_at: Optional[str] = None
