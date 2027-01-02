package api

import (
    "encoding/json"
    "fmt"
    "net/url"
    "strings"
    sdktypes "github.com/sdkwork/im-sdk-generated/types"
    sdkhttp "github.com/sdkwork/im-sdk-generated/http"
)

type CloudApi struct {
    client *sdkhttp.Client
}

func NewCloudApi(client *sdkhttp.Client) *CloudApi {
    return &CloudApi{client: client}
}

// List application users
func (a *CloudApi) UsersList(pageSize *int, cursor *string, status *string) (sdktypes.CloudUsersListResponse, error) {
    query := BuildQueryString([]QueryParameterSpec{
        {Name: "page_size", Value: func() interface{} { if pageSize == nil { return nil }; return *pageSize }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "cursor", Value: func() interface{} { if cursor == nil { return nil }; return *cursor }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "status", Value: func() interface{} { if status == nil { return nil }; return *status }(), Style: "form", Explode: true, AllowReserved: false},
    })
    raw, err := a.client.Get(AppendQueryString(ImApiPath("/cloud/users"), query), nil, nil)
    if err != nil {
        var zero sdktypes.CloudUsersListResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudUsersListResponse](raw)
}

// Create an application user
func (a *CloudApi) UsersCreate(body sdktypes.CloudCreateUserRequest) (sdktypes.CloudUsersCreateResponse201, error) {
    raw, err := a.client.Post(ImApiPath("/cloud/users"), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudUsersCreateResponse201
        return zero, err
    }
    return decodeResult[sdktypes.CloudUsersCreateResponse201](raw)
}

// Retrieve an application user
func (a *CloudApi) UsersRetrieve(userId string) (sdktypes.CloudUsersRetrieveResponse, error) {
    raw, err := a.client.Get(ImApiPath(fmt.Sprintf("/cloud/users/%s", SerializePathParameter(userId, PathParameterSpec{Name: "userId", Style: "simple", Explode: false}))), nil, nil)
    if err != nil {
        var zero sdktypes.CloudUsersRetrieveResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudUsersRetrieveResponse](raw)
}

// Update an application user
func (a *CloudApi) UsersUpdate(userId string, body sdktypes.CloudUpdateUserRequest) (sdktypes.CloudUsersUpdateResponse, error) {
    raw, err := a.client.Patch(ImApiPath(fmt.Sprintf("/cloud/users/%s", SerializePathParameter(userId, PathParameterSpec{Name: "userId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudUsersUpdateResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudUsersUpdateResponse](raw)
}

// Issue an application user login token
func (a *CloudApi) UsersTokensCreate(userId string, body sdktypes.CloudIssueTokenRequest) (sdktypes.CloudUsersTokensCreateResponse201, error) {
    raw, err := a.client.Post(ImApiPath(fmt.Sprintf("/cloud/users/%s/tokens", SerializePathParameter(userId, PathParameterSpec{Name: "userId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudUsersTokensCreateResponse201
        return zero, err
    }
    return decodeResult[sdktypes.CloudUsersTokensCreateResponse201](raw)
}

// Retrieve an application conversation
func (a *CloudApi) ConversationsRetrieve(conversationId string) (sdktypes.CloudConversationsRetrieveResponse, error) {
    raw, err := a.client.Get(ImApiPath(fmt.Sprintf("/cloud/conversations/%s", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), nil, nil)
    if err != nil {
        var zero sdktypes.CloudConversationsRetrieveResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudConversationsRetrieveResponse](raw)
}

// List application conversation messages
func (a *CloudApi) MessagesList(conversationId string, pageSize *int, beforeSeq *string, afterSeq *string) (sdktypes.CloudMessagesListResponse, error) {
    query := BuildQueryString([]QueryParameterSpec{
        {Name: "page_size", Value: func() interface{} { if pageSize == nil { return nil }; return *pageSize }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "before_seq", Value: func() interface{} { if beforeSeq == nil { return nil }; return *beforeSeq }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "after_seq", Value: func() interface{} { if afterSeq == nil { return nil }; return *afterSeq }(), Style: "form", Explode: true, AllowReserved: false},
    })
    raw, err := a.client.Get(AppendQueryString(ImApiPath(fmt.Sprintf("/cloud/conversations/%s/messages", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), query), nil, nil)
    if err != nil {
        var zero sdktypes.CloudMessagesListResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudMessagesListResponse](raw)
}

// Send a message as the application or an application user
func (a *CloudApi) MessagesCreate(conversationId string, body sdktypes.CloudSendMessageRequest) (sdktypes.CloudMessagesCreateResponse201, error) {
    raw, err := a.client.Post(ImApiPath(fmt.Sprintf("/cloud/conversations/%s/messages", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudMessagesCreateResponse201
        return zero, err
    }
    return decodeResult[sdktypes.CloudMessagesCreateResponse201](raw)
}

// Create an application group conversation
func (a *CloudApi) GroupsCreate(body sdktypes.CloudCreateGroupConversationRequest) (sdktypes.CloudGroupsCreateResponse201, error) {
    raw, err := a.client.Post(ImApiPath("/cloud/conversations/groups"), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudGroupsCreateResponse201
        return zero, err
    }
    return decodeResult[sdktypes.CloudGroupsCreateResponse201](raw)
}

// Retrieve application usage for a calendar month
func (a *CloudApi) UsageRetrieve(period *string) (sdktypes.CloudUsageRetrieveResponse, error) {
    query := BuildQueryString([]QueryParameterSpec{
        {Name: "period", Value: func() interface{} { if period == nil { return nil }; return *period }(), Style: "form", Explode: true, AllowReserved: false},
    })
    raw, err := a.client.Get(AppendQueryString(ImApiPath("/cloud/usage"), query), nil, nil)
    if err != nil {
        var zero sdktypes.CloudUsageRetrieveResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudUsageRetrieveResponse](raw)
}

// Retrieve the current application user
func (a *CloudApi) ClientMeRetrieve() (sdktypes.CloudClientMeRetrieveResponse, error) {
    raw, err := a.client.Get(ImApiPath("/cloud/client/me"), nil, nil)
    if err != nil {
        var zero sdktypes.CloudClientMeRetrieveResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientMeRetrieveResponse](raw)
}

// Create or reuse a direct conversation
func (a *CloudApi) ClientDirectConversationsCreate(body sdktypes.CloudCreateDirectConversationRequest) (sdktypes.CloudClientDirectConversationsCreateResponse201, error) {
    raw, err := a.client.Post(ImApiPath("/cloud/client/conversations/direct"), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudClientDirectConversationsCreateResponse201
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientDirectConversationsCreateResponse201](raw)
}

// Create a group conversation
func (a *CloudApi) ClientGroupConversationsCreate(body sdktypes.CloudCreateGroupConversationRequest) (sdktypes.CloudClientGroupConversationsCreateResponse201, error) {
    raw, err := a.client.Post(ImApiPath("/cloud/client/conversations/groups"), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudClientGroupConversationsCreateResponse201
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientGroupConversationsCreateResponse201](raw)
}

// List the current user inbox
func (a *CloudApi) ClientConversationsList(pageSize *int, cursor *string) (sdktypes.CloudClientConversationsListResponse, error) {
    query := BuildQueryString([]QueryParameterSpec{
        {Name: "page_size", Value: func() interface{} { if pageSize == nil { return nil }; return *pageSize }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "cursor", Value: func() interface{} { if cursor == nil { return nil }; return *cursor }(), Style: "form", Explode: true, AllowReserved: false},
    })
    raw, err := a.client.Get(AppendQueryString(ImApiPath("/cloud/client/conversations"), query), nil, nil)
    if err != nil {
        var zero sdktypes.CloudClientConversationsListResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientConversationsListResponse](raw)
}

// Retrieve a conversation
func (a *CloudApi) ClientConversationsRetrieve(conversationId string) (sdktypes.CloudClientConversationsRetrieveResponse, error) {
    raw, err := a.client.Get(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), nil, nil)
    if err != nil {
        var zero sdktypes.CloudClientConversationsRetrieveResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientConversationsRetrieveResponse](raw)
}

// Update group conversation metadata
func (a *CloudApi) ClientConversationsUpdate(conversationId string, body sdktypes.CloudUpdateConversationRequest) (sdktypes.CloudClientConversationsUpdateResponse, error) {
    raw, err := a.client.Patch(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudClientConversationsUpdateResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientConversationsUpdateResponse](raw)
}

// List conversation history
func (a *CloudApi) ClientMessagesList(conversationId string, pageSize *int, beforeSeq *string, afterSeq *string) (sdktypes.CloudClientMessagesListResponse, error) {
    query := BuildQueryString([]QueryParameterSpec{
        {Name: "page_size", Value: func() interface{} { if pageSize == nil { return nil }; return *pageSize }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "before_seq", Value: func() interface{} { if beforeSeq == nil { return nil }; return *beforeSeq }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "after_seq", Value: func() interface{} { if afterSeq == nil { return nil }; return *afterSeq }(), Style: "form", Explode: true, AllowReserved: false},
    })
    raw, err := a.client.Get(AppendQueryString(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s/messages", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), query), nil, nil)
    if err != nil {
        var zero sdktypes.CloudClientMessagesListResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientMessagesListResponse](raw)
}

// Send a message as the current user
func (a *CloudApi) ClientMessagesCreate(conversationId string, body sdktypes.CloudSendMessageRequest) (sdktypes.CloudClientMessagesCreateResponse201, error) {
    raw, err := a.client.Post(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s/messages", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudClientMessagesCreateResponse201
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientMessagesCreateResponse201](raw)
}

// Edit a message sent by the current user
func (a *CloudApi) ClientMessagesUpdate(conversationId string, messageId string, body sdktypes.CloudEditMessageRequest) (sdktypes.CloudClientMessagesUpdateResponse, error) {
    raw, err := a.client.Patch(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s/messages/%s", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}), SerializePathParameter(messageId, PathParameterSpec{Name: "messageId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudClientMessagesUpdateResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientMessagesUpdateResponse](raw)
}

// Recall a message
func (a *CloudApi) ClientMessagesRecall(conversationId string, messageId string) (sdktypes.CloudClientMessagesRecallResponse, error) {
    raw, err := a.client.Post(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s/messages/%s/recall", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}), SerializePathParameter(messageId, PathParameterSpec{Name: "messageId", Style: "simple", Explode: false}))), nil, nil, nil, "")
    if err != nil {
        var zero sdktypes.CloudClientMessagesRecallResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientMessagesRecallResponse](raw)
}

// Mark a conversation read through a sequence
func (a *CloudApi) ClientConversationsRead(conversationId string, body sdktypes.CloudMarkReadRequest) (sdktypes.CloudClientConversationsReadResponse, error) {
    raw, err := a.client.Post(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s/read", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudClientConversationsReadResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientConversationsReadResponse](raw)
}

// List conversation members
func (a *CloudApi) ClientMembersList(conversationId string, pageSize *int, cursor *string) (sdktypes.CloudClientMembersListResponse, error) {
    query := BuildQueryString([]QueryParameterSpec{
        {Name: "page_size", Value: func() interface{} { if pageSize == nil { return nil }; return *pageSize }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "cursor", Value: func() interface{} { if cursor == nil { return nil }; return *cursor }(), Style: "form", Explode: true, AllowReserved: false},
    })
    raw, err := a.client.Get(AppendQueryString(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s/members", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), query), nil, nil)
    if err != nil {
        var zero sdktypes.CloudClientMembersListResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientMembersListResponse](raw)
}

// Add group conversation members
func (a *CloudApi) ClientMembersCreate(conversationId string, body sdktypes.CloudAddMembersRequest) (sdktypes.CloudClientMembersCreateResponse201, error) {
    raw, err := a.client.Post(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s/members", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudClientMembersCreateResponse201
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientMembersCreateResponse201](raw)
}

// Remove a group conversation member
func (a *CloudApi) ClientMembersDelete(conversationId string, userId string) (struct{}, error) {
    raw, err := a.client.Delete(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s/members/%s", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}), SerializePathParameter(userId, PathParameterSpec{Name: "userId", Style: "simple", Explode: false}))), nil, nil)
    if err != nil {
        var zero struct{}
        return zero, err
    }
    return decodeResult[struct{}](raw)
}

// Update a conversation member
func (a *CloudApi) ClientMembersUpdate(conversationId string, userId string, body sdktypes.CloudUpdateMemberRequest) (sdktypes.CloudClientMembersUpdateResponse, error) {
    raw, err := a.client.Patch(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s/members/%s", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}), SerializePathParameter(userId, PathParameterSpec{Name: "userId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudClientMembersUpdateResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientMembersUpdateResponse](raw)
}

// Leave a conversation
func (a *CloudApi) ClientConversationsLeave(conversationId string) (sdktypes.CloudClientConversationsLeaveResponse, error) {
    raw, err := a.client.Post(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s/leave", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), nil, nil, nil, "")
    if err != nil {
        var zero sdktypes.CloudClientConversationsLeaveResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientConversationsLeaveResponse](raw)
}

// Dissolve a group conversation
func (a *CloudApi) ClientConversationsDissolve(conversationId string) (sdktypes.CloudClientConversationsDissolveResponse, error) {
    raw, err := a.client.Post(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s/dissolve", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), nil, nil, nil, "")
    if err != nil {
        var zero sdktypes.CloudClientConversationsDissolveResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientConversationsDissolveResponse](raw)
}

// Transfer group ownership
func (a *CloudApi) ClientConversationsTransfer(conversationId string, body sdktypes.CloudTransferOwnerRequest) (sdktypes.CloudClientConversationsTransferResponse, error) {
    raw, err := a.client.Post(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s/transfer", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudClientConversationsTransferResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientConversationsTransferResponse](raw)
}

// Update per-user conversation preferences
func (a *CloudApi) ClientConversationsPreferencesUpdate(conversationId string, body sdktypes.CloudConversationPreferencesRequest) (sdktypes.CloudClientConversationsPreferencesUpdateResponse, error) {
    raw, err := a.client.Put(ImApiPath(fmt.Sprintf("/cloud/client/conversations/%s/preferences", SerializePathParameter(conversationId, PathParameterSpec{Name: "conversationId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudClientConversationsPreferencesUpdateResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientConversationsPreferencesUpdateResponse](raw)
}

// List per-user sync events after a sequence
func (a *CloudApi) ClientSyncList(since *string, pageSize *int) (sdktypes.CloudClientSyncListResponse, error) {
    query := BuildQueryString([]QueryParameterSpec{
        {Name: "since", Value: func() interface{} { if since == nil { return nil }; return *since }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "page_size", Value: func() interface{} { if pageSize == nil { return nil }; return *pageSize }(), Style: "form", Explode: true, AllowReserved: false},
    })
    raw, err := a.client.Get(AppendQueryString(ImApiPath("/cloud/client/sync"), query), nil, nil)
    if err != nil {
        var zero sdktypes.CloudClientSyncListResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientSyncListResponse](raw)
}

// List the current user devices
func (a *CloudApi) ClientMeDevicesList() (sdktypes.CloudClientMeDevicesListResponse, error) {
    raw, err := a.client.Get(ImApiPath("/cloud/client/me/devices"), nil, nil)
    if err != nil {
        var zero sdktypes.CloudClientMeDevicesListResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientMeDevicesListResponse](raw)
}

// Revoke a user device and its sessions
func (a *CloudApi) ClientMeDevicesDelete(deviceId string) (struct{}, error) {
    raw, err := a.client.Delete(ImApiPath(fmt.Sprintf("/cloud/client/me/devices/%s", SerializePathParameter(deviceId, PathParameterSpec{Name: "deviceId", Style: "simple", Explode: false}))), nil, nil)
    if err != nil {
        var zero struct{}
        return zero, err
    }
    return decodeResult[struct{}](raw)
}

// Revoke a user session
func (a *CloudApi) ClientSessionsRevoke(sessionId string) (sdktypes.CloudClientSessionsRevokeResponse, error) {
    raw, err := a.client.Post(ImApiPath(fmt.Sprintf("/cloud/client/sessions/%s/revoke", SerializePathParameter(sessionId, PathParameterSpec{Name: "sessionId", Style: "simple", Explode: false}))), nil, nil, nil, "")
    if err != nil {
        var zero sdktypes.CloudClientSessionsRevokeResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientSessionsRevokeResponse](raw)
}

// Revoke the current user session
func (a *CloudApi) ClientLogout() (sdktypes.CloudClientLogoutResponse, error) {
    raw, err := a.client.Post(ImApiPath("/cloud/client/logout"), nil, nil, nil, "")
    if err != nil {
        var zero sdktypes.CloudClientLogoutResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientLogoutResponse](raw)
}

// List application game rooms
func (a *CloudApi) GameRoomsList(pageSize *int, cursor *string, status *string) (sdktypes.CloudGameRoomsListResponse, error) {
    query := BuildQueryString([]QueryParameterSpec{
        {Name: "page_size", Value: func() interface{} { if pageSize == nil { return nil }; return *pageSize }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "cursor", Value: func() interface{} { if cursor == nil { return nil }; return *cursor }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "status", Value: func() interface{} { if status == nil { return nil }; return *status }(), Style: "form", Explode: true, AllowReserved: false},
    })
    raw, err := a.client.Get(AppendQueryString(ImApiPath("/cloud/game_rooms"), query), nil, nil)
    if err != nil {
        var zero sdktypes.CloudGameRoomsListResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudGameRoomsListResponse](raw)
}

// Create an application game room
func (a *CloudApi) GameRoomsCreate(body sdktypes.CloudCreateGameRoomRequest) (sdktypes.CloudGameRoomsCreateResponse201, error) {
    raw, err := a.client.Post(ImApiPath("/cloud/game_rooms"), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudGameRoomsCreateResponse201
        return zero, err
    }
    return decodeResult[sdktypes.CloudGameRoomsCreateResponse201](raw)
}

// Retrieve an application game room
func (a *CloudApi) GameRoomsRetrieve(roomId string) (sdktypes.CloudGameRoomsRetrieveResponse, error) {
    raw, err := a.client.Get(ImApiPath(fmt.Sprintf("/cloud/game_rooms/%s", SerializePathParameter(roomId, PathParameterSpec{Name: "roomId", Style: "simple", Explode: false}))), nil, nil)
    if err != nil {
        var zero sdktypes.CloudGameRoomsRetrieveResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudGameRoomsRetrieveResponse](raw)
}

// Update an application game room
func (a *CloudApi) GameRoomsUpdate(roomId string, body sdktypes.CloudUpdateGameRoomRequest) (sdktypes.CloudGameRoomsUpdateResponse, error) {
    raw, err := a.client.Patch(ImApiPath(fmt.Sprintf("/cloud/game_rooms/%s", SerializePathParameter(roomId, PathParameterSpec{Name: "roomId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudGameRoomsUpdateResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudGameRoomsUpdateResponse](raw)
}

// Dissolve an application game room
func (a *CloudApi) GameRoomsDelete(roomId string) (struct{}, error) {
    raw, err := a.client.Delete(ImApiPath(fmt.Sprintf("/cloud/game_rooms/%s", SerializePathParameter(roomId, PathParameterSpec{Name: "roomId", Style: "simple", Explode: false}))), nil, nil)
    if err != nil {
        var zero struct{}
        return zero, err
    }
    return decodeResult[struct{}](raw)
}

// List active application game rooms
func (a *CloudApi) ClientGameRoomsList(pageSize *int, cursor *string) (sdktypes.CloudClientGameRoomsListResponse, error) {
    query := BuildQueryString([]QueryParameterSpec{
        {Name: "page_size", Value: func() interface{} { if pageSize == nil { return nil }; return *pageSize }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "cursor", Value: func() interface{} { if cursor == nil { return nil }; return *cursor }(), Style: "form", Explode: true, AllowReserved: false},
    })
    raw, err := a.client.Get(AppendQueryString(ImApiPath("/cloud/client/game_rooms"), query), nil, nil)
    if err != nil {
        var zero sdktypes.CloudClientGameRoomsListResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientGameRoomsListResponse](raw)
}

// Join a game room
func (a *CloudApi) ClientGameRoomsJoin(roomId string) (sdktypes.CloudClientGameRoomsJoinResponse, error) {
    raw, err := a.client.Post(ImApiPath(fmt.Sprintf("/cloud/client/game_rooms/%s/join", SerializePathParameter(roomId, PathParameterSpec{Name: "roomId", Style: "simple", Explode: false}))), nil, nil, nil, "")
    if err != nil {
        var zero sdktypes.CloudClientGameRoomsJoinResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientGameRoomsJoinResponse](raw)
}

// Leave a game room
func (a *CloudApi) ClientGameRoomsLeave(roomId string) (sdktypes.CloudClientGameRoomsLeaveResponse, error) {
    raw, err := a.client.Post(ImApiPath(fmt.Sprintf("/cloud/client/game_rooms/%s/leave", SerializePathParameter(roomId, PathParameterSpec{Name: "roomId", Style: "simple", Explode: false}))), nil, nil, nil, "")
    if err != nil {
        var zero sdktypes.CloudClientGameRoomsLeaveResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudClientGameRoomsLeaveResponse](raw)
}

type PathParameterSpec struct {
    Name    string
    Style   string
    Explode bool
}

func SerializePathParameter(value interface{}, spec PathParameterSpec) string {
    if value == nil {
        return ""
    }
    style := spec.Style
    if style == "" {
        style = "simple"
    }

    switch typed := value.(type) {
    case []string:
        return SerializePathArray(spec.Name, stringSliceToInterface(typed), style, spec.Explode)
    case []int:
        return SerializePathArray(spec.Name, intSliceToInterface(typed), style, spec.Explode)
    case []interface{}:
        return SerializePathArray(spec.Name, typed, style, spec.Explode)
    case map[string]string:
        return SerializePathObject(spec.Name, stringMapToInterface(typed), style, spec.Explode)
    case map[string]int:
        return SerializePathObject(spec.Name, intMapToInterface(typed), style, spec.Explode)
    case map[string]interface{}:
        return SerializePathObject(spec.Name, typed, style, spec.Explode)
    default:
        return PathPrefix(spec.Name, style) + url.PathEscape(fmt.Sprint(value))
    }
}

func SerializePathArray(name string, values []interface{}, style string, explode bool) string {
    serialized := make([]string, 0, len(values))
    for _, item := range values {
        if item != nil {
            serialized = append(serialized, url.PathEscape(fmt.Sprint(item)))
        }
    }
    if len(serialized) == 0 {
        return PathPrefix(name, style)
    }
    if style == "matrix" {
        if explode {
            parts := make([]string, 0, len(serialized))
            for _, item := range serialized {
                parts = append(parts, ";"+name+"="+item)
            }
            return strings.Join(parts, "")
        }
        return ";" + name + "=" + strings.Join(serialized, ",")
    }
    separator := ","
    if explode {
        separator = "."
    }
    return PathPrefix(name, style) + strings.Join(serialized, separator)
}

func SerializePathObject(name string, values map[string]interface{}, style string, explode bool) string {
    entries := make([]string, 0, len(values)*2)
    exploded := make([]string, 0, len(values))
    for key, value := range values {
        if value == nil {
            continue
        }
        escapedKey := url.PathEscape(key)
        escapedValue := url.PathEscape(fmt.Sprint(value))
        if explode {
            if style == "matrix" {
                exploded = append(exploded, ";"+escapedKey+"="+escapedValue)
            } else {
                exploded = append(exploded, escapedKey+"="+escapedValue)
            }
        } else {
            entries = append(entries, escapedKey, escapedValue)
        }
    }
    if style == "matrix" {
        if explode {
            return strings.Join(exploded, "")
        }
        return ";" + name + "=" + strings.Join(entries, ",")
    }
    if explode {
        separator := ","
        if style == "label" {
            separator = "."
        }
        return PathPrefix(name, style) + strings.Join(exploded, separator)
    }
    return PathPrefix(name, style) + strings.Join(entries, ",")
}

func PathPrefix(name string, style string) string {
    if style == "label" {
        return "."
    }
    if style == "matrix" {
        return ";" + name
    }
    return ""
}
type QueryParameterSpec struct {
    Name          string
    Value         interface{}
    Style         string
    Explode       bool
    AllowReserved bool
    ContentType   string
}

func BuildQueryString(parameters []QueryParameterSpec) string {
    pairs := make([]string, 0)
    for _, parameter := range parameters {
        AppendSerializedParameter(&pairs, parameter)
    }
    return strings.Join(pairs, "&")
}

func AppendSerializedParameter(pairs *[]string, parameter QueryParameterSpec) {
    if parameter.Value == nil {
        return
    }

    if parameter.ContentType != "" {
        encoded, _ := json.Marshal(parameter.Value)
        *pairs = append(*pairs, url.QueryEscape(parameter.Name)+"="+EncodeQueryValue(string(encoded), parameter.AllowReserved))
        return
    }

    style := parameter.Style
    if style == "" {
        style = "form"
    }

    switch value := parameter.Value.(type) {
    case []string:
        AppendArrayParameter(pairs, parameter.Name, stringSliceToInterface(value), style, parameter.Explode, parameter.AllowReserved)
    case []int:
        AppendArrayParameter(pairs, parameter.Name, intSliceToInterface(value), style, parameter.Explode, parameter.AllowReserved)
    case []interface{}:
        AppendArrayParameter(pairs, parameter.Name, value, style, parameter.Explode, parameter.AllowReserved)
    case map[string]int:
        AppendObjectParameter(pairs, parameter.Name, intMapToInterface(value), style, parameter.Explode, parameter.AllowReserved)
    case map[string]string:
        AppendObjectParameter(pairs, parameter.Name, stringMapToInterface(value), style, parameter.Explode, parameter.AllowReserved)
    case map[string]interface{}:
        if style == "deepObject" {
            AppendDeepObjectParameter(pairs, parameter.Name, value, parameter.AllowReserved)
        } else {
            AppendObjectParameter(pairs, parameter.Name, value, style, parameter.Explode, parameter.AllowReserved)
        }
    default:
        *pairs = append(*pairs, url.QueryEscape(parameter.Name)+"="+EncodeQueryValue(fmt.Sprint(value), parameter.AllowReserved))
    }
}

func AppendArrayParameter(pairs *[]string, name string, value []interface{}, style string, explode bool, allowReserved bool) {
    values := make([]string, 0, len(value))
    for _, item := range value {
        if item != nil {
            values = append(values, fmt.Sprint(item))
        }
    }
    if len(values) == 0 {
        return
    }
    if style == "form" && explode {
        for _, item := range values {
            *pairs = append(*pairs, url.QueryEscape(name)+"="+EncodeQueryValue(item, allowReserved))
        }
        return
    }
    *pairs = append(*pairs, url.QueryEscape(name)+"="+EncodeQueryValue(strings.Join(values, ","), allowReserved))
}

func AppendObjectParameter(pairs *[]string, name string, value map[string]interface{}, style string, explode bool, allowReserved bool) {
    entries := make([]string, 0, len(value)*2)
    for key, item := range value {
        if item == nil {
            continue
        }
        if style == "form" && explode {
            *pairs = append(*pairs, url.QueryEscape(key)+"="+EncodeQueryValue(fmt.Sprint(item), allowReserved))
            continue
        }
        entries = append(entries, key, fmt.Sprint(item))
    }
    if len(entries) == 0 {
        return
    }
    if !(style == "form" && explode) {
        *pairs = append(*pairs, url.QueryEscape(name)+"="+EncodeQueryValue(strings.Join(entries, ","), allowReserved))
    }
}

func AppendDeepObjectParameter(pairs *[]string, name string, value map[string]interface{}, allowReserved bool) {
    for key, item := range value {
        if item == nil {
            continue
        }
        *pairs = append(*pairs, url.QueryEscape(fmt.Sprintf("%s[%s]", name, key))+"="+EncodeQueryValue(fmt.Sprint(item), allowReserved))
    }
}

func EncodeQueryValue(value string, allowReserved bool) string {
    encoded := url.QueryEscape(value)
    if !allowReserved {
        return encoded
    }
    replacements := map[string]string{
        "%3A": ":", "%2F": "/", "%3F": "?", "%23": "#",
        "%5B": "[", "%5D": "]", "%40": "@", "%21": "!",
        "%24": "$", "%26": "&", "%27": "'", "%28": "(",
        "%29": ")", "%2A": "*", "%2B": "+", "%2C": ",",
        "%3B": ";", "%3D": "=",
    }
    for escaped, reserved := range replacements {
        encoded = strings.ReplaceAll(encoded, escaped, reserved)
    }
    return encoded
}



func stringSliceToInterface(values []string) []interface{} {
    result := make([]interface{}, 0, len(values))
    for _, value := range values {
        result = append(result, value)
    }
    return result
}

func intSliceToInterface(values []int) []interface{} {
    result := make([]interface{}, 0, len(values))
    for _, value := range values {
        result = append(result, value)
    }
    return result
}

func stringMapToInterface(values map[string]string) map[string]interface{} {
    result := make(map[string]interface{}, len(values))
    for key, value := range values {
        result[key] = value
    }
    return result
}

func intMapToInterface(values map[string]int) map[string]interface{} {
    result := make(map[string]interface{}, len(values))
    for key, value := range values {
        result[key] = value
    }
    return result
}
