from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudSendMessageRequest:
    message_type: str
    payload: Optional[Dict[str, Any]] = None
    client_msg_id: Optional[str] = None
    reply_to_message_id: Optional[str] = None
    sender_user_id: Optional[str] = None
    conversation_id: Optional[str] = None
