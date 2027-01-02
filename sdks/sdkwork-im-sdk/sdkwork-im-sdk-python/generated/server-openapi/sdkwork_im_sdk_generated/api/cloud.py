from typing import Any, Dict, List, Optional
from ..http_client import HttpClient
from ..models import CloudAddMembersRequest, CloudClientConversationsDissolveResponse, CloudClientConversationsLeaveResponse, CloudClientConversationsListResponse, CloudClientConversationsPreferencesUpdateResponse, CloudClientConversationsReadResponse, CloudClientConversationsRetrieveResponse, CloudClientConversationsTransferResponse, CloudClientConversationsUpdateResponse, CloudClientDirectConversationsCreateResponse201, CloudClientGameRoomsJoinResponse, CloudClientGameRoomsLeaveResponse, CloudClientGameRoomsListResponse, CloudClientGroupConversationsCreateResponse201, CloudClientLogoutResponse, CloudClientMeDevicesListResponse, CloudClientMembersCreateResponse201, CloudClientMembersListResponse, CloudClientMembersUpdateResponse, CloudClientMeRetrieveResponse, CloudClientMessagesCreateResponse201, CloudClientMessagesListResponse, CloudClientMessagesRecallResponse, CloudClientMessagesUpdateResponse, CloudClientSessionsRevokeResponse, CloudClientSyncListResponse, CloudConversationPreferencesRequest, CloudConversationsRetrieveResponse, CloudCreateDirectConversationRequest, CloudCreateGameRoomRequest, CloudCreateGroupConversationRequest, CloudCreateUserRequest, CloudEditMessageRequest, CloudGameRoomsCreateResponse201, CloudGameRoomsListResponse, CloudGameRoomsRetrieveResponse, CloudGameRoomsUpdateResponse, CloudGroupsCreateResponse201, CloudIssueTokenRequest, CloudMarkReadRequest, CloudMessagesCreateResponse201, CloudMessagesListResponse, CloudSendMessageRequest, CloudTransferOwnerRequest, CloudUpdateConversationRequest, CloudUpdateGameRoomRequest, CloudUpdateMemberRequest, CloudUpdateUserRequest, CloudUsageRetrieveResponse, CloudUsersCreateResponse201, CloudUsersListResponse, CloudUsersRetrieveResponse, CloudUsersTokensCreateResponse201, CloudUsersUpdateResponse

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



class CloudApi:
    """cloud cloud API client."""

    def __init__(self, client: HttpClient):
        self._client = client
        self.cloud_users = CloudCloudUsersApi(client)
        self.cloud_conversations = CloudCloudConversationsApi(client)
        self.cloud_messages = CloudCloudMessagesApi(client)
        self.cloud_groups = CloudCloudGroupsApi(client)
        self.cloud_usage = CloudCloudUsageApi(client)
        self.cloud_client = CloudCloudClientApi(client)
        self.cloud_game_rooms = CloudCloudGameRoomsApi(client)


class CloudCloudUsersApi:
    """cloud cloud.cloud_users API client."""

    def __init__(self, client: HttpClient):
        self._client = client
        self.tokens = CloudCloudUsersTokensApi(client)


    def list(self, page_size: Optional[int] = None, cursor: Optional[str] = None, status: Optional[str] = None) -> CloudUsersListResponse:
        """List application users"""
        query = build_query_string([
            {'name': 'page_size', 'value': page_size, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'cursor', 'value': cursor, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'status', 'value': status, 'style': 'form', 'explode': True, 'allow_reserved': False},
        ])
        return self._client.get(_append_query_string(f"/im/v3/api/cloud/users", query))

    def create(self, body: CloudCreateUserRequest) -> CloudUsersCreateResponse201:
        """Create an application user"""
        return self._client.post(f"/im/v3/api/cloud/users", json=body)

    def retrieve(self, user_id: str) -> CloudUsersRetrieveResponse:
        """Retrieve an application user"""
        return self._client.get(f"/im/v3/api/cloud/users/{serialize_path_parameter(user_id, {'name': 'userId', 'style': 'simple', 'explode': False})}")

    def update(self, user_id: str, body: CloudUpdateUserRequest) -> CloudUsersUpdateResponse:
        """Update an application user"""
        return self._client.patch(f"/im/v3/api/cloud/users/{serialize_path_parameter(user_id, {'name': 'userId', 'style': 'simple', 'explode': False})}", json=body)

class CloudCloudUsersTokensApi:
    """cloud cloud.cloud_users.tokens API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def create(self, user_id: str, body: CloudIssueTokenRequest) -> CloudUsersTokensCreateResponse201:
        """Issue an application user login token"""
        return self._client.post(f"/im/v3/api/cloud/users/{serialize_path_parameter(user_id, {'name': 'userId', 'style': 'simple', 'explode': False})}/tokens", json=body)

class CloudCloudConversationsApi:
    """cloud cloud.cloud_conversations API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def retrieve(self, conversation_id: str) -> CloudConversationsRetrieveResponse:
        """Retrieve an application conversation"""
        return self._client.get(f"/im/v3/api/cloud/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}")

class CloudCloudMessagesApi:
    """cloud cloud.cloud_messages API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def list(self, conversation_id: str, page_size: Optional[int] = None, before_seq: Optional[str] = None, after_seq: Optional[str] = None) -> CloudMessagesListResponse:
        """List application conversation messages"""
        query = build_query_string([
            {'name': 'page_size', 'value': page_size, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'before_seq', 'value': before_seq, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'after_seq', 'value': after_seq, 'style': 'form', 'explode': True, 'allow_reserved': False},
        ])
        return self._client.get(_append_query_string(f"/im/v3/api/cloud/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/messages", query))

    def create(self, conversation_id: str, body: CloudSendMessageRequest) -> CloudMessagesCreateResponse201:
        """Send a message as the application or an application user"""
        return self._client.post(f"/im/v3/api/cloud/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/messages", json=body)

class CloudCloudGroupsApi:
    """cloud cloud.cloud_groups API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def create(self, body: CloudCreateGroupConversationRequest) -> CloudGroupsCreateResponse201:
        """Create an application group conversation"""
        return self._client.post(f"/im/v3/api/cloud/conversations/groups", json=body)

class CloudCloudUsageApi:
    """cloud cloud.cloud_usage API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def retrieve(self, period: Optional[str] = None) -> CloudUsageRetrieveResponse:
        """Retrieve application usage for a calendar month"""
        query = build_query_string([
            {'name': 'period', 'value': period, 'style': 'form', 'explode': True, 'allow_reserved': False},
        ])
        return self._client.get(_append_query_string(f"/im/v3/api/cloud/usage", query))

class CloudCloudClientApi:
    """cloud cloud.cloud_client API client."""

    def __init__(self, client: HttpClient):
        self._client = client
        self.me = CloudCloudClientMeApi(client)
        self.direct_conversations = CloudCloudClientDirectConversationsApi(client)
        self.group_conversations = CloudCloudClientGroupConversationsApi(client)
        self.conversations = CloudCloudClientConversationsApi(client)
        self.messages = CloudCloudClientMessagesApi(client)
        self.members = CloudCloudClientMembersApi(client)
        self.sync = CloudCloudClientSyncApi(client)
        self.me_devices = CloudCloudClientMeDevicesApi(client)
        self.sessions = CloudCloudClientSessionsApi(client)
        self.game_rooms = CloudCloudClientGameRoomsApi(client)


    def logout(self) -> CloudClientLogoutResponse:
        """Revoke the current user session"""
        return self._client.post(f"/im/v3/api/cloud/client/logout")

class CloudCloudClientMeApi:
    """cloud cloud.cloud_client.me API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def retrieve(self) -> CloudClientMeRetrieveResponse:
        """Retrieve the current application user"""
        return self._client.get(f"/im/v3/api/cloud/client/me")

class CloudCloudClientDirectConversationsApi:
    """cloud cloud.cloud_client.direct_conversations API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def create(self, body: CloudCreateDirectConversationRequest) -> CloudClientDirectConversationsCreateResponse201:
        """Create or reuse a direct conversation"""
        return self._client.post(f"/im/v3/api/cloud/client/conversations/direct", json=body)

class CloudCloudClientGroupConversationsApi:
    """cloud cloud.cloud_client.group_conversations API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def create(self, body: CloudCreateGroupConversationRequest) -> CloudClientGroupConversationsCreateResponse201:
        """Create a group conversation"""
        return self._client.post(f"/im/v3/api/cloud/client/conversations/groups", json=body)

class CloudCloudClientConversationsApi:
    """cloud cloud.cloud_client.conversations API client."""

    def __init__(self, client: HttpClient):
        self._client = client
        self.preferences = CloudCloudClientConversationsPreferencesApi(client)


    def list(self, page_size: Optional[int] = None, cursor: Optional[str] = None) -> CloudClientConversationsListResponse:
        """List the current user inbox"""
        query = build_query_string([
            {'name': 'page_size', 'value': page_size, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'cursor', 'value': cursor, 'style': 'form', 'explode': True, 'allow_reserved': False},
        ])
        return self._client.get(_append_query_string(f"/im/v3/api/cloud/client/conversations", query))

    def retrieve(self, conversation_id: str) -> CloudClientConversationsRetrieveResponse:
        """Retrieve a conversation"""
        return self._client.get(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}")

    def update(self, conversation_id: str, body: CloudUpdateConversationRequest) -> CloudClientConversationsUpdateResponse:
        """Update group conversation metadata"""
        return self._client.patch(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}", json=body)

    def read(self, conversation_id: str, body: CloudMarkReadRequest) -> CloudClientConversationsReadResponse:
        """Mark a conversation read through a sequence"""
        return self._client.post(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/read", json=body)

    def leave(self, conversation_id: str) -> CloudClientConversationsLeaveResponse:
        """Leave a conversation"""
        return self._client.post(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/leave")

    def dissolve(self, conversation_id: str) -> CloudClientConversationsDissolveResponse:
        """Dissolve a group conversation"""
        return self._client.post(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/dissolve")

    def transfer(self, conversation_id: str, body: CloudTransferOwnerRequest) -> CloudClientConversationsTransferResponse:
        """Transfer group ownership"""
        return self._client.post(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/transfer", json=body)

class CloudCloudClientConversationsPreferencesApi:
    """cloud cloud.cloud_client.conversations.preferences API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def update(self, conversation_id: str, body: CloudConversationPreferencesRequest) -> CloudClientConversationsPreferencesUpdateResponse:
        """Update per-user conversation preferences"""
        return self._client.put(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/preferences", json=body)

class CloudCloudClientMessagesApi:
    """cloud cloud.cloud_client.messages API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def list(self, conversation_id: str, page_size: Optional[int] = None, before_seq: Optional[str] = None, after_seq: Optional[str] = None) -> CloudClientMessagesListResponse:
        """List conversation history"""
        query = build_query_string([
            {'name': 'page_size', 'value': page_size, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'before_seq', 'value': before_seq, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'after_seq', 'value': after_seq, 'style': 'form', 'explode': True, 'allow_reserved': False},
        ])
        return self._client.get(_append_query_string(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/messages", query))

    def create(self, conversation_id: str, body: CloudSendMessageRequest) -> CloudClientMessagesCreateResponse201:
        """Send a message as the current user"""
        return self._client.post(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/messages", json=body)

    def update(self, conversation_id: str, message_id: str, body: CloudEditMessageRequest) -> CloudClientMessagesUpdateResponse:
        """Edit a message sent by the current user"""
        return self._client.patch(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/messages/{serialize_path_parameter(message_id, {'name': 'messageId', 'style': 'simple', 'explode': False})}", json=body)

    def recall(self, conversation_id: str, message_id: str) -> CloudClientMessagesRecallResponse:
        """Recall a message"""
        return self._client.post(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/messages/{serialize_path_parameter(message_id, {'name': 'messageId', 'style': 'simple', 'explode': False})}/recall")

class CloudCloudClientMembersApi:
    """cloud cloud.cloud_client.members API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def list(self, conversation_id: str, page_size: Optional[int] = None, cursor: Optional[str] = None) -> CloudClientMembersListResponse:
        """List conversation members"""
        query = build_query_string([
            {'name': 'page_size', 'value': page_size, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'cursor', 'value': cursor, 'style': 'form', 'explode': True, 'allow_reserved': False},
        ])
        return self._client.get(_append_query_string(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/members", query))

    def create(self, conversation_id: str, body: CloudAddMembersRequest) -> CloudClientMembersCreateResponse201:
        """Add group conversation members"""
        return self._client.post(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/members", json=body)

    def delete(self, conversation_id: str, user_id: str) -> None:
        """Remove a group conversation member"""
        return self._client.delete(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/members/{serialize_path_parameter(user_id, {'name': 'userId', 'style': 'simple', 'explode': False})}")

    def update(self, conversation_id: str, user_id: str, body: CloudUpdateMemberRequest) -> CloudClientMembersUpdateResponse:
        """Update a conversation member"""
        return self._client.patch(f"/im/v3/api/cloud/client/conversations/{serialize_path_parameter(conversation_id, {'name': 'conversationId', 'style': 'simple', 'explode': False})}/members/{serialize_path_parameter(user_id, {'name': 'userId', 'style': 'simple', 'explode': False})}", json=body)

class CloudCloudClientSyncApi:
    """cloud cloud.cloud_client.sync API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def list(self, since: Optional[str] = None, page_size: Optional[int] = None) -> CloudClientSyncListResponse:
        """List per-user sync events after a sequence"""
        query = build_query_string([
            {'name': 'since', 'value': since, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'page_size', 'value': page_size, 'style': 'form', 'explode': True, 'allow_reserved': False},
        ])
        return self._client.get(_append_query_string(f"/im/v3/api/cloud/client/sync", query))

class CloudCloudClientMeDevicesApi:
    """cloud cloud.cloud_client.me_devices API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def list(self) -> CloudClientMeDevicesListResponse:
        """List the current user devices"""
        return self._client.get(f"/im/v3/api/cloud/client/me/devices")

    def delete(self, device_id: str) -> None:
        """Revoke a user device and its sessions"""
        return self._client.delete(f"/im/v3/api/cloud/client/me/devices/{serialize_path_parameter(device_id, {'name': 'deviceId', 'style': 'simple', 'explode': False})}")

class CloudCloudClientSessionsApi:
    """cloud cloud.cloud_client.sessions API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def revoke(self, session_id: str) -> CloudClientSessionsRevokeResponse:
        """Revoke a user session"""
        return self._client.post(f"/im/v3/api/cloud/client/sessions/{serialize_path_parameter(session_id, {'name': 'sessionId', 'style': 'simple', 'explode': False})}/revoke")

class CloudCloudClientGameRoomsApi:
    """cloud cloud.cloud_client.game_rooms API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def list(self, page_size: Optional[int] = None, cursor: Optional[str] = None) -> CloudClientGameRoomsListResponse:
        """List active application game rooms"""
        query = build_query_string([
            {'name': 'page_size', 'value': page_size, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'cursor', 'value': cursor, 'style': 'form', 'explode': True, 'allow_reserved': False},
        ])
        return self._client.get(_append_query_string(f"/im/v3/api/cloud/client/game_rooms", query))

    def join(self, room_id: str) -> CloudClientGameRoomsJoinResponse:
        """Join a game room"""
        return self._client.post(f"/im/v3/api/cloud/client/game_rooms/{serialize_path_parameter(room_id, {'name': 'roomId', 'style': 'simple', 'explode': False})}/join")

    def leave(self, room_id: str) -> CloudClientGameRoomsLeaveResponse:
        """Leave a game room"""
        return self._client.post(f"/im/v3/api/cloud/client/game_rooms/{serialize_path_parameter(room_id, {'name': 'roomId', 'style': 'simple', 'explode': False})}/leave")

class CloudCloudGameRoomsApi:
    """cloud cloud.cloud_game_rooms API client."""

    def __init__(self, client: HttpClient):
        self._client = client


    def list(self, page_size: Optional[int] = None, cursor: Optional[str] = None, status: Optional[str] = None) -> CloudGameRoomsListResponse:
        """List application game rooms"""
        query = build_query_string([
            {'name': 'page_size', 'value': page_size, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'cursor', 'value': cursor, 'style': 'form', 'explode': True, 'allow_reserved': False},
            {'name': 'status', 'value': status, 'style': 'form', 'explode': True, 'allow_reserved': False},
        ])
        return self._client.get(_append_query_string(f"/im/v3/api/cloud/game_rooms", query))

    def create(self, body: CloudCreateGameRoomRequest) -> CloudGameRoomsCreateResponse201:
        """Create an application game room"""
        return self._client.post(f"/im/v3/api/cloud/game_rooms", json=body)

    def retrieve(self, room_id: str) -> CloudGameRoomsRetrieveResponse:
        """Retrieve an application game room"""
        return self._client.get(f"/im/v3/api/cloud/game_rooms/{serialize_path_parameter(room_id, {'name': 'roomId', 'style': 'simple', 'explode': False})}")

    def update(self, room_id: str, body: CloudUpdateGameRoomRequest) -> CloudGameRoomsUpdateResponse:
        """Update an application game room"""
        return self._client.patch(f"/im/v3/api/cloud/game_rooms/{serialize_path_parameter(room_id, {'name': 'roomId', 'style': 'simple', 'explode': False})}", json=body)

    def delete(self, room_id: str) -> None:
        """Dissolve an application game room"""
        return self._client.delete(f"/im/v3/api/cloud/game_rooms/{serialize_path_parameter(room_id, {'name': 'roomId', 'style': 'simple', 'explode': False})}")
