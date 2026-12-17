from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudCreateCredentialRequest:
    kind: str
    name: Optional[str] = None
    scopes: Optional[List[str]] = None
    expires_at: Optional[str] = None
