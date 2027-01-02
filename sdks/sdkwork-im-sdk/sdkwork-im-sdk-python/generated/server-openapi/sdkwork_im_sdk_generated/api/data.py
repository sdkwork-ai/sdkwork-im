from typing import Any, Dict, List, Optional
from ..http_client import HttpClient
from ..models import AckDataMessagesRequest, AddDataMemberRequest, CreateDataChannelRequest, DataChannelsAckResponse, DataChannelsCreateResponse201, DataChannelsListResponse, DataChannelsMembersCreateResponse201, DataChannelsMembersListResponse, DataChannelsMessagesCreateResponse201, DataChannelsMessagesListResponse, DataChannelsRetrieveResponse, DataChannelsUpdateResponse, DataStatsRetrieveResponse, PublishDataMessageRequest, UpdateDataChannelRequest

def _append_query_string(path: str, raw_query_string: str) -> str:
    query = raw_query_string.lstrip('?')
    if not query:
        return path
    separator = '&' if '?' in path else '?'
    return f"{path}{separator}{query}"

def serialize_path_parameter(value: Any, spec: Dict[str, Any]) -> str:
    if value is None:
        return ''

    style = str(spec.get('style') or 'simple')
    name = str(spec.get('name') or '')
    explode = bool(spec.get('explode'))
    if isinstance(value, (list, tuple)):
        return serialize_path_array(name, value, style, explode)
    if isinstance(value, dict):
        return serialize_path_object(name, value, style, explode)
    return path_prefix(name, style) + encode_path_value(serialize_path_primitive(value))


def serialize_path_array(name: str, values: Any, style: str, explode: bool) -> str:
    serialized = [encode_path_value(serialize_path_primitive(item)) for item in values if item is not None]
    if not serialized:
        return path_prefix(name, style)
    if style == 'matrix':
        return ''.join(f";{name}={item}" for item in serialized) if explode else f";{name}={','.join(serialized)}"
    return path_prefix(name, style) + ('.' if explode else ',').join(serialized)


def serialize_path_object(name: str, value: Dict[str, Any], style: str, explode: bool) -> str:
    entries = [(key, entry_value) for key, entry_value in value.items() if entry_value is not None]
    if not entries:
        return path_prefix(name, style)
    if style == 'matrix':
        if explode:
            return ''.join(f";{encode_path_value(str(key))}={encode_path_value(serialize_path_primitive(entry_value))}" for key, entry_value in entries)
        serialized = ','.join(item for key, entry_value in entries for item in (encode_path_value(str(key)), encode_path_value(serialize_path_primitive(entry_value))))
        return f";{name}={serialized}"
    if explode:
        separator = '.' if style == 'label' else ','
        serialized = separator.join(f"{encode_path_value(str(key))}={encode_path_value(serialize_path_primitive(entry_value))}" for key, entry_value in entries)
    else:
        serialized = ','.join(item for key, entry_value in entries for item in (encode_path_value(str(key)), encode_path_value(serialize_path_primitive(entry_value))))
    return path_prefix(name, style) + serialized


def path_prefix(name: str, style: str) -> str:
    if style == 'label':
        return '.'
    if style == 'matrix':
        return f";{name}"
    return ''


def encode_path_value(value: str) -> str:
    from urllib.parse import quote

    return quote(value, safe='')


def serialize_path_primitive(value: Any) -> str:
    if isinstance(value, dict):
        import json

        return json.dumps(value, separators=(',', ':'))
    return str(value)


def build_query_string(parameters: List[Dict[str, Any]]) -> str:
    pairs: List[str] = []
    for parameter in parameters:
        append_serialized_parameter(pairs, parameter)
    return '&'.join(pairs)


def append_serialized_parameter(pairs: List[str], parameter: Dict[str, Any]) -> None:
    value = parameter.get('value')
    if value is None:
        return

    name = str(parameter.get('name') or '')
    allow_reserved = bool(parameter.get('allow_reserved'))
    content_type = parameter.get('content_type')
    if content_type:
        import json

        pairs.append(f"{encode_query_component(name)}={encode_query_value(json.dumps(value, separators=(',', ':')), allow_reserved)}")
        return

    style = str(parameter.get('style') or 'form')
    explode = bool(parameter.get('explode'))
    if style == 'deepObject':
        append_deep_object_parameter(pairs, name, value, allow_reserved)
        return
    if isinstance(value, (list, tuple)):
        append_array_parameter(pairs, name, value, style, explode, allow_reserved)
        return
    if isinstance(value, dict):
        append_object_parameter(pairs, name, value, style, explode, allow_reserved)
        return

    pairs.append(f"{encode_query_component(name)}={encode_query_value(serialize_primitive(value), allow_reserved)}")


def append_array_parameter(
    pairs: List[str],
    name: str,
    value: Any,
    style: str,
    explode: bool,
    allow_reserved: bool,
) -> None:
    values = [serialize_primitive(item) for item in value if item is not None]
    if not values:
        return

    if style == 'form' and explode:
        for item in values:
            pairs.append(f"{encode_query_component(name)}={encode_query_value(item, allow_reserved)}")
        return

    pairs.append(f"{encode_query_component(name)}={encode_query_value(','.join(values), allow_reserved)}")


def append_object_parameter(
    pairs: List[str],
    name: str,
    value: Dict[str, Any],
    style: str,
    explode: bool,
    allow_reserved: bool,
) -> None:
    entries = [(key, entry_value) for key, entry_value in value.items() if entry_value is not None]
    if not entries:
        return

    if style == 'form' and explode:
        for key, entry_value in entries:
            pairs.append(f"{encode_query_component(str(key))}={encode_query_value(serialize_primitive(entry_value), allow_reserved)}")
        return

    serialized = ','.join(
        item
        for key, entry_value in entries
        for item in (str(key), serialize_primitive(entry_value))
    )
    pairs.append(f"{encode_query_component(name)}={encode_query_value(serialized, allow_reserved)}")


def append_deep_object_parameter(pairs: List[str], name: str, value: Any, allow_reserved: bool) -> None:
    if not isinstance(value, dict):
        pairs.append(f"{encode_query_component(name)}={encode_query_value(serialize_primitive(value), allow_reserved)}")
        return

    for key, entry_value in value.items():
        if entry_value is None:
            continue
        pairs.append(f"{encode_query_component(f'{name}[{key}]')}={encode_query_value(serialize_primitive(entry_value), allow_reserved)}")


def serialize_primitive(value: Any) -> str:
    if isinstance(value, dict):
        import json

        return json.dumps(value, separators=(',', ':'))
    return str(value)


def encode_query_component(value: str) -> str:
    from urllib.parse import quote

    return quote(value, safe='')


def encode_query_value(value: str, allow_reserved: bool) -> str:
    from urllib.parse import quote

    return quote(value, safe=':/?#[]@!$&\'()*+,;=' if allow_reserved else '')



class DataApi:
    """data data API client."""

    def __init__(self, client: HttpClient):
        self._client = client
        self.channels = DataChannelsApi(client)
        self.stats = DataStatsApi(client)


class DataChannelsApi:
    """data data.channels API client."""

    def __init__(self, client: HttpClient):
        self._client = client
        self.members = DataChannelsMembersApi(client)
        self.messages = DataChannelsMessagesApi(client)


    def list(self, page_size: Optional[int] = None, cursor: Optional[str] = None) -> DataChannelsListResponse:
        """List data channels visible to the caller with cursor pagination"""
        query = build_query_string([
            {'name': 'page_size', 'value': page_size, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'cursor', 'value': cursor, 'style': 'form', 'explode': True, 'allow_reserved': False},
        ])
        return self._client.get(_append_query_string(f"/im/v3/api/data/channels", query))

    def create(self, body: CreateDataChannelRequest) -> DataChannelsCreateResponse201:
        """Create a direct, group, or broadcast data channel"""
        return self._client.post(f"/im/v3/api/data/channels", json=body)

    def retrieve(self, channel_id: str) -> DataChannelsRetrieveResponse:
        """Retrieve one data channel visible to the caller"""
        return self._client.get(f"/im/v3/api/data/channels/{serialize_path_parameter(channel_id, {'name': 'channelId', 'style': 'simple', 'explode': False})}")

    def update(self, channel_id: str, body: UpdateDataChannelRequest) -> DataChannelsUpdateResponse:
        """Update data channel policy for the channel owner"""
        return self._client.patch(f"/im/v3/api/data/channels/{serialize_path_parameter(channel_id, {'name': 'channelId', 'style': 'simple', 'explode': False})}", json=body)

    def delete(self, channel_id: str) -> None:
        """Delete a data channel owned by the caller"""
        return self._client.delete(f"/im/v3/api/data/channels/{serialize_path_parameter(channel_id, {'name': 'channelId', 'style': 'simple', 'explode': False})}")

    def create_ack(self, channel_id: str, body: AckDataMessagesRequest) -> DataChannelsAckResponse:
        """Acknowledge delivered data channel messages through a sequence"""
        return self._client.post(f"/im/v3/api/data/channels/{serialize_path_parameter(channel_id, {'name': 'channelId', 'style': 'simple', 'explode': False})}/ack", json=body)

class DataChannelsMembersApi:
    """data data.channels.members API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def list(self, channel_id: str, page_size: Optional[int] = None, cursor: Optional[str] = None) -> DataChannelsMembersListResponse:
        """List members of a data channel"""
        query = build_query_string([
            {'name': 'page_size', 'value': page_size, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'cursor', 'value': cursor, 'style': 'form', 'explode': True, 'allow_reserved': False},
        ])
        return self._client.get(_append_query_string(f"/im/v3/api/data/channels/{serialize_path_parameter(channel_id, {'name': 'channelId', 'style': 'simple', 'explode': False})}/members", query))

    def create(self, channel_id: str, body: AddDataMemberRequest) -> DataChannelsMembersCreateResponse201:
        """Add or join a data channel member"""
        return self._client.post(f"/im/v3/api/data/channels/{serialize_path_parameter(channel_id, {'name': 'channelId', 'style': 'simple', 'explode': False})}/members", json=body)

    def delete(self, channel_id: str, principal_id: str) -> None:
        """Remove a member from a data channel or leave it"""
        return self._client.delete(f"/im/v3/api/data/channels/{serialize_path_parameter(channel_id, {'name': 'channelId', 'style': 'simple', 'explode': False})}/members/{serialize_path_parameter(principal_id, {'name': 'principalId', 'style': 'simple', 'explode': False})}")

class DataChannelsMessagesApi:
    """data data.channels.messages API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def list(self, channel_id: str, page_size: Optional[int] = None, cursor: Optional[str] = None) -> DataChannelsMessagesListResponse:
        """Pull retained data channel messages after a cursor"""
        query = build_query_string([
            {'name': 'page_size', 'value': page_size, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'cursor', 'value': cursor, 'style': 'form', 'explode': True, 'allow_reserved': False},
        ])
        return self._client.get(_append_query_string(f"/im/v3/api/data/channels/{serialize_path_parameter(channel_id, {'name': 'channelId', 'style': 'simple', 'explode': False})}/messages", query))

    def create(self, channel_id: str, body: PublishDataMessageRequest) -> DataChannelsMessagesCreateResponse201:
        """Publish a data message to a channel"""
        return self._client.post(f"/im/v3/api/data/channels/{serialize_path_parameter(channel_id, {'name': 'channelId', 'style': 'simple', 'explode': False})}/messages", json=body)

class DataStatsApi:
    """data data.stats API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def list(self) -> DataStatsRetrieveResponse:
        """Retrieve data transfer runtime statistics"""
        return self._client.get(f"/im/v3/api/data/stats")
