from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any, Literal

if TYPE_CHECKING:
    from .cloud_credential import CloudCredential


@dataclass
class CloudCredentialRotation:
    accepted: Literal[True]
    credential: CloudCredential
    secret: str
    resource_id: Optional[str] = None
    status: Optional[str] = None
