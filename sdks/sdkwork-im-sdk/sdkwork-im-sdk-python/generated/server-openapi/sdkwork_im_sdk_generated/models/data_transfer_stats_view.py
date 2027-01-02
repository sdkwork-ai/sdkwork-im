from __future__ import annotations
from dataclasses import dataclass
from typing import TYPE_CHECKING, Optional, List, Dict, Any


@dataclass
class DataTransferStatsView:
    channel_count: str
    active_link_count: str
    total_channels_created: str
    total_channels_deleted: str
    total_messages_published: str
    total_message_bytes: str
    total_deliveries: str
    total_realtime_dropped: str
    total_backpressure_dropped: str
    total_rate_limited: str
    total_duplicates: str
    total_trimmed_messages: str
    pending_messages: str
