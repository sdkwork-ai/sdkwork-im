from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any

if TYPE_CHECKING:
    from .cloud_environment import CloudEnvironment


@dataclass
class CloudApplication:
    application_id: str
    app_key: str
    name: str
    description: str
    app_type: str
    status: str
    environments: List[CloudEnvironment]
    created_by: str
    created_at: str
    updated_at: str
    icon_url: Optional[str] = None
    disabled_at: Optional[str] = None
