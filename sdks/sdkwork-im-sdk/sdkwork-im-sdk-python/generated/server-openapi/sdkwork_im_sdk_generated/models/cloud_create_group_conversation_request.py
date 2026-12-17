from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudCreateGroupConversationRequest:
    name: str
    member_user_ids: List[str]
    max_members: Optional[str] = None
    avatar_url: Optional[str] = None
    owner_user_id: Optional[str] = None
