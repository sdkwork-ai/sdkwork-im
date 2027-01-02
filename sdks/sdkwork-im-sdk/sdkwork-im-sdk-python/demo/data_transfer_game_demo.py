#!/usr/bin/env python3
"""Complete game data-transfer demo for the generated Python IM SDK.

The demo declares a game-defined transfer profile, maps it onto the generic
IM data channel policy, publishes the uniform game data envelope, pulls and
verifies retained messages, acknowledges delivery, and cleans up channels.

Run with:
    IM_BASE_URL=http://127.0.0.1:28080 IM_AUTH_TOKEN=... IM_ACCESS_TOKEN=... \\
        python demo/data_transfer_game_demo.py
"""

from __future__ import annotations

import base64
import json
import os
import re
import time
from dataclasses import dataclass
from typing import Any, Dict, List, Optional

from sdkwork_im_sdk_generated import (
    AckDataMessagesRequest,
    AddDataMemberRequest,
    CreateDataChannelRequest,
    PublishDataMessageRequest,
    SdkConfig,
    SdkworkImClient,
)

GAME_KEY_METADATA_KEY = "sdkwork.game.key"
SCENARIO_METADATA_KEY = "sdkwork.data.scenario"
SCHEMA_METADATA_KEY = "sdkwork.data.schema"
SCHEMA_VERSION_METADATA_KEY = "sdkwork.data.schemaVersion"

PROFILE_TOKEN_RE = re.compile(r"^[a-z0-9][a-z0-9._-]*$")

SCENARIO_DEFAULTS: Dict[str, Dict[str, Any]] = {
    "realtime-state": {
        "mode": "group",
        "delivery_class": "realtime",
        "allowed_protocols": ["udp", "tcp", "quic", "websocket"],
    },
    "reliable-event": {
        "mode": "group",
        "delivery_class": "standard",
        "allowed_protocols": ["tcp", "quic", "websocket", "http"],
    },
    "bulk-snapshot": {
        "mode": "group",
        "delivery_class": "bulk",
        "allowed_protocols": ["tcp", "quic", "websocket", "http"],
    },
    "broadcast-announcement": {
        "mode": "broadcast",
        "delivery_class": "standard",
        "allowed_protocols": ["tcp", "websocket"],
    },
}


def validate_profile_token(field: str, value: str, max_bytes: int) -> str:
    normalized = value.strip()
    if not normalized or len(normalized.encode("utf-8")) > max_bytes:
        raise ValueError(f"{field} must contain 1 to {max_bytes} bytes.")
    if not PROFILE_TOKEN_RE.match(normalized):
        raise ValueError(
            f"{field} must match [a-z0-9][a-z0-9._-]* (lowercase letters, digits, '.', '_' or '-')."
        )
    return normalized


@dataclass(frozen=True)
class GameDataProfile:
    game_key: str
    scenario: str
    schema: str
    schema_version: int = 1
    name: Optional[str] = None
    mode: Optional[str] = None
    direct_peer_principal_id: Optional[str] = None
    delivery_class: Optional[str] = None
    allowed_protocols: Optional[List[str]] = None
    ttl_ms: Optional[str] = None
    max_members: Optional[int] = None
    max_payload_bytes: Optional[str] = None
    max_retained_messages: Optional[int] = None
    metadata: Optional[Dict[str, str]] = None

    def resolve(self) -> Dict[str, Any]:
        game_key = validate_profile_token("game_key", self.game_key, 64)
        schema = validate_profile_token("schema", self.schema, 128)
        defaults = SCENARIO_DEFAULTS.get(self.scenario)
        if defaults is None:
            raise ValueError(f"unsupported data transfer scenario: {self.scenario}")
        if self.schema_version <= 0:
            raise ValueError("schema_version must be a positive integer.")
        mode = self.mode or defaults["mode"]
        delivery_class = self.delivery_class or defaults["delivery_class"]
        if self.scenario == "broadcast-announcement" and mode != "broadcast":
            raise ValueError('scenario broadcast-announcement requires mode "broadcast".')
        if mode == "direct" and not (self.direct_peer_principal_id or "").strip():
            raise ValueError("direct_peer_principal_id is required for direct channels.")
        if self.scenario == "realtime-state" and delivery_class != "realtime":
            raise ValueError('scenario realtime-state requires delivery_class "realtime".')
        if self.scenario == "reliable-event" and delivery_class != "standard":
            raise ValueError('scenario reliable-event requires delivery_class "standard".')
        if self.scenario == "bulk-snapshot" and delivery_class != "bulk":
            raise ValueError('scenario bulk-snapshot requires delivery_class "bulk".')
        if self.scenario == "broadcast-announcement" and delivery_class != "standard":
            raise ValueError(
                'scenario broadcast-announcement requires delivery_class "standard".'
            )
        profile_metadata = dict(self.metadata or {})
        for reserved in (
            GAME_KEY_METADATA_KEY,
            SCENARIO_METADATA_KEY,
            SCHEMA_METADATA_KEY,
            SCHEMA_VERSION_METADATA_KEY,
        ):
            if reserved in profile_metadata:
                raise ValueError(
                    f"metadata key {reserved} is managed by the game data profile helper."
                )
        allowed_protocols = list(self.allowed_protocols or defaults["allowed_protocols"])
        if not allowed_protocols:
            raise ValueError("allowed_protocols must not be empty.")
        metadata = {
            **profile_metadata,
            GAME_KEY_METADATA_KEY: game_key,
            SCENARIO_METADATA_KEY: self.scenario,
            SCHEMA_METADATA_KEY: schema,
            SCHEMA_VERSION_METADATA_KEY: str(self.schema_version),
        }
        return {
            "game_key": game_key,
            "scenario": self.scenario,
            "schema": schema,
            "schema_version": self.schema_version,
            "name": (self.name or "").strip() or f"{game_key}-{self.scenario}",
            "mode": mode,
            "direct_peer_principal_id": (
                self.direct_peer_principal_id.strip()
                if mode == "direct" and self.direct_peer_principal_id
                else None
            ),
            "delivery_class": delivery_class,
            "allowed_protocols": allowed_protocols,
            "ttl_ms": self.ttl_ms,
            "max_members": self.max_members,
            "max_payload_bytes": self.max_payload_bytes,
            "max_retained_messages": self.max_retained_messages,
            "metadata": metadata,
        }

    def to_create_request(self) -> CreateDataChannelRequest:
        resolved = self.resolve()
        return CreateDataChannelRequest(
            name=resolved["name"],
            mode=resolved["mode"],
            delivery_class=resolved["delivery_class"],
            allowed_protocols=resolved["allowed_protocols"],
            direct_peer_principal_id=resolved["direct_peer_principal_id"],
            max_members=resolved["max_members"],
            max_payload_bytes=resolved["max_payload_bytes"],
            ttl_ms=resolved["ttl_ms"],
            max_retained_messages=resolved["max_retained_messages"],
            metadata=resolved["metadata"],
        )

    def envelope(self, payload: Any, sent_at_ms: Optional[str] = None) -> Dict[str, Any]:
        resolved = self.resolve()
        return {
            "schema": resolved["schema"],
            "schemaVersion": resolved["schema_version"],
            "gameKey": resolved["game_key"],
            "sentAtMs": sent_at_ms or str(int(time.time() * 1000)),
            "payload": payload,
        }


def parse_envelope(value: Any) -> Dict[str, Any]:
    if isinstance(value, str):
        value = json.loads(value)
    if not isinstance(value, dict):
        raise ValueError("game data envelope must be a JSON object.")
    game_key = validate_profile_token("gameKey", str(value.get("gameKey", "")), 64)
    schema = validate_profile_token("schema", str(value.get("schema", "")), 128)
    schema_version = value.get("schemaVersion")
    if not isinstance(schema_version, int) or isinstance(schema_version, bool) or schema_version <= 0:
        raise ValueError("schemaVersion must be a positive integer.")
    sent_at_ms = str(value.get("sentAtMs", ""))
    if not re.match(r"^[0-9]+$", sent_at_ms):
        raise ValueError("sentAtMs must be a non-negative decimal int64 string.")
    if "payload" not in value:
        raise ValueError("game data envelope requires payload.")
    return {
        "schema": schema,
        "schemaVersion": schema_version,
        "gameKey": game_key,
        "sentAtMs": sent_at_ms,
        "payload": value["payload"],
    }


def _env(name: str, default: Optional[str] = None) -> str:
    value = (os.environ.get(name) or default or "").strip()
    if not value:
        raise RuntimeError(f"{name} is required.")
    return value


def _game_key() -> str:
    raw = (_env("IM_GAME_KEY", "sdkwork-demo")).lower()
    normalized = re.sub(r"^[^a-z0-9]+", "", re.sub(r"[^a-z0-9._-]+", "-", raw))
    return (normalized or "sdkwork-demo")[:64]


def _item_data(response: Any) -> Dict[str, Any]:
    if not isinstance(response, dict):
        raise RuntimeError(f"unexpected response: {response!r}")
    data = response.get("data")
    if not isinstance(data, dict):
        raise RuntimeError(f"response did not contain data: {response!r}")
    item = data.get("item", data)
    if not isinstance(item, dict):
        raise RuntimeError(f"response item is not an object: {response!r}")
    return item


def _run_scenario(
    client: SdkworkImClient,
    profile: GameDataProfile,
    payload: Any,
    peer_id: str,
    protocol: str,
) -> None:
    resolved = profile.resolve()
    print(f"\nScenario {resolved['scenario']} ({resolved['schema']})")
    created = _item_data(client.data.channels.create(profile.to_create_request()))
    channel_id = created.get("channelId")
    if not isinstance(channel_id, str) or not channel_id:
        raise RuntimeError(f"create channel did not return channelId: {created!r}")
    try:
        if resolved["scenario"] == "broadcast-announcement":
            role = "subscriber"
        elif resolved["mode"] == "direct":
            role = None
        else:
            role = "member"
        if role is not None:
            client.data.channels.members.create(
                channel_id,
                AddDataMemberRequest(principal_id=peer_id, role=role),
            )
        envelope = profile.envelope(payload)
        published = _item_data(
            client.data.channels.messages.create(
                channel_id,
                PublishDataMessageRequest(
                    client_message_id=f"{resolved['scenario']}-{int(time.time() * 1000)}",
                    delivery_class=resolved["delivery_class"],
                    protocol=protocol,
                    content_type="application/json",
                    payload=base64.b64encode(json.dumps(envelope).encode("utf-8")).decode(
                        "ascii"
                    ),
                ),
            )
        )
        message = published.get("message", {})
        print(
            "  published seq={} bytes={} contentType={}".format(
                message.get("seq"), message.get("payloadBytes"), message.get("contentType")
            )
        )
        page = client.data.channels.messages.list(channel_id, page_size=20)
        data = page.get("data", {}) if isinstance(page, dict) else {}
        items = data.get("items", []) if isinstance(data, dict) else []
        if not items:
            raise RuntimeError(f"channel {channel_id} has no retained messages to verify.")
        last_seq = "0"
        for item in items:
            raw_payload = item.get("payload", "")
            decoded = json.loads(base64.b64decode(raw_payload).decode("utf-8"))
            parsed = parse_envelope(decoded)
            print(
                f"  pulled seq={item.get('seq')} schema={parsed['schema']} "
                f"v{parsed['schemaVersion']} game={parsed['gameKey']}"
            )
            last_seq = str(item.get("seq", last_seq))
        client.data.channels.create_ack(
            channel_id,
            AckDataMessagesRequest(acked_seq=last_seq),
        )
    finally:
        try:
            client.data.channels.delete(channel_id)
        except Exception as error:  # pragma: no cover - best-effort cleanup
            print(f"  cleanup failed for {channel_id}: {error}")


def main() -> None:
    base_url = _env("IM_BASE_URL", "http://127.0.0.1:28080")
    auth_token = _env("IM_AUTH_TOKEN")
    access_token = _env("IM_ACCESS_TOKEN")
    peer_id = _env("IM_DEMO_PEER_ID", "2")
    game_key = _game_key()
    suffix = format(int(time.time() * 1000), "x")

    client = SdkworkImClient(SdkConfig(base_url=base_url))
    client.set_auth_token(auth_token).set_access_token(access_token)
    print(f"IM data transfer game demo base={base_url} game={game_key}")

    _run_scenario(
        client,
        GameDataProfile(
            game_key=game_key,
            scenario="realtime-state",
            schema="game.demo.direct-state.v1",
            name=f"{game_key}-direct-{suffix}",
            mode="direct",
            direct_peer_principal_id=peer_id,
            allowed_protocols=["udp", "tcp"],
            ttl_ms="15000",
        ),
        {"x": 10, "y": 20, "tick": 1},
        peer_id,
        "udp",
    )
    _run_scenario(
        client,
        GameDataProfile(
            game_key=game_key,
            scenario="reliable-event",
            schema="game.demo.match-event.v1",
            name=f"{game_key}-group-{suffix}",
            mode="group",
            allowed_protocols=["tcp", "websocket", "http"],
            max_members=8,
            max_retained_messages=128,
            metadata={"demo.owner": "python-sdk"},
        ),
        {"action": "move", "from": "e2", "to": "e4", "seq": 1},
        peer_id,
        "tcp",
    )
    _run_scenario(
        client,
        GameDataProfile(
            game_key=game_key,
            scenario="bulk-snapshot",
            schema="game.demo.replay-snapshot.v1",
            name=f"{game_key}-bulk-{suffix}",
            mode="group",
            allowed_protocols=["tcp", "websocket", "http"],
            max_payload_bytes="1048576",
            max_retained_messages=16,
            metadata={"demo.compression": "none"},
        ),
        {
            "room": "demo-room",
            "tick": 120,
            "entities": [
                {"id": f"e-{index}", "x": index % 32, "y": index // 32}
                for index in range(256)
            ],
        },
        peer_id,
        "tcp",
    )
    _run_scenario(
        client,
        GameDataProfile(
            game_key=game_key,
            scenario="broadcast-announcement",
            schema="game.demo.arena-notice.v1",
            name=f"{game_key}-arena-{suffix}",
            mode="broadcast",
            allowed_protocols=["tcp", "websocket"],
            max_members=1024,
            metadata={"demo.channel": "arena"},
        ),
        {"event": "season-start", "season": 3},
        peer_id,
        "websocket",
    )
    print("\nIM data transfer game demo completed.")


if __name__ == "__main__":
    main()
