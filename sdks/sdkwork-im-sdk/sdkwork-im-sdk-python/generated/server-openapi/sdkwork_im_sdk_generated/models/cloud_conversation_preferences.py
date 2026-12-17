from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudConversationPreferences:
    conversation_id: str
    pinned: bool
    muted: bool
    hidden: bool
