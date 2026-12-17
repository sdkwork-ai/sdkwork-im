from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudMessage:
    conversation_id: str
    message_id: str
    message_seq: str
    sender_kind: str
    sender_user_id: str
    message_type: str
    payload: Dict[str, Any]
    status: str
    created_at: str
    updated_at: str
    client_msg_id: Optional[str] = None
    reply_to_message_id: Optional[str] = None
    edited_at: Optional[str] = None
    recalled_at: Optional[str] = None
