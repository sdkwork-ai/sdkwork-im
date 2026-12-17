from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudUpdateConversationRequest:
    name: Optional[str] = None
    avatar_url: Optional[str] = None
    announcement: Optional[str] = None
