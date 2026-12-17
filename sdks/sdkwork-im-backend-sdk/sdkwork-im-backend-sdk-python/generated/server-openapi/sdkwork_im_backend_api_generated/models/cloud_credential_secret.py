from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .cloud_credential import CloudCredential


@dataclass
class CloudCredentialSecret:
    credential: CloudCredential
    secret: str
