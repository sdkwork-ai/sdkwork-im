from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudToken:
    user_id: str
    session_id: str
    device_id: str
    token: str
    expires_at: str
