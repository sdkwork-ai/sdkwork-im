from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudConversation:
    conversation_id: str
    conversation_type: str
    name: str
    announcement: str
    member_count: str
    max_members: str
    status: str
    last_message_seq: str
    unread_count: str
    pinned: bool
    muted: bool
    created_at: str
    updated_at: str
    avatar_url: Optional[str] = None
    owner_user_id: Optional[str] = None
    peer_user_id: Optional[str] = None
    last_message_id: Optional[str] = None
    last_message_at: Optional[str] = None
    last_message_summary: Optional[str] = None
