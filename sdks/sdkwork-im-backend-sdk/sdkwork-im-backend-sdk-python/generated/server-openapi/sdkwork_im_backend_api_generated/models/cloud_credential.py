from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudCredential:
    credential_id: str
    application_id: str
    environment: str
    kind: str
    name: str
    secret_prefix: str
    scopes: List[str]
    status: str
    created_by: str
    created_at: str
    last_used_at: Optional[str] = None
    expires_at: Optional[str] = None
    revoked_at: Optional[str] = None
