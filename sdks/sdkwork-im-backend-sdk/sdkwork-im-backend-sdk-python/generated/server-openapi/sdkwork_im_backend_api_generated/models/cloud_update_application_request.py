from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class CloudUpdateApplicationRequest:
    name: Optional[str] = None
    description: Optional[str] = None
    icon_url: Optional[str] = None
    app_type: Optional[str] = None
    status: Optional[str] = None
    settings: Optional[Dict[str, Any]] = None
