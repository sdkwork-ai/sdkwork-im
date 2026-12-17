from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudConversationPreferencesRequest:
    pinned: Optional[bool] = None
    muted: Optional[bool] = None
    hidden: Optional[bool] = None
