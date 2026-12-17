from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudEnvironment:
    environment: str
    status: str
    settings: Dict[str, Any]
    created_at: str
    updated_at: str
