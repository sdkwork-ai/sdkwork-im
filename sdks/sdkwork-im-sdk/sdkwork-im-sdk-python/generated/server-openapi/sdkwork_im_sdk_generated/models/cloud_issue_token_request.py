from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudIssueTokenRequest:
    device_id: Optional[str] = None
    device_name: Optional[str] = None
    device_type: Optional[str] = None
    os_version: Optional[str] = None
    client_version: Optional[str] = None
    expires_in_seconds: Optional[str] = None
