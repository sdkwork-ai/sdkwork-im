from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudDevice:
    device_id: str
    user_id: str
    device_name: str
    device_type: str
    os_version: str
    client_version: str
    status: str
    created_at: str
    last_active_at: str
    revoked_at: Optional[str] = None
