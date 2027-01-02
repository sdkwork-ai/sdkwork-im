using System;
using System.Collections.Generic;
using System.Threading.Tasks;
using Sdkwork.Im.Sdk.Generated.Models;
using SdkHttpClient = Sdkwork.Im.Sdk.Generated.Http.HttpClient;

namespace Sdkwork.Im.Sdk.Generated.Api
{
    public class CloudApi
    {
        private readonly SdkHttpClient _client;

        public CloudApi(SdkHttpClient client)
        {
            _client = client;
        }

        /// <summary>
        /// List application users
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudUsersListResponse?> UsersListAsync(int? pageSize = null, string? cursor = null, string? status = null)
        {
            var queryString = BuildQueryString(new[]
            {
                new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
                new QueryParameterSpec("cursor", cursor, "form", true, false, null),
                new QueryParameterSpec("status", status, "form", true, false, null),
            });
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudUsersListResponse>(ApiPaths.AppendQueryString(ApiPaths.ImPath("/cloud/users"), queryString));
        }

        /// <summary>
        /// Create an application user
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudUsersCreateResponse201?> UsersCreateAsync(Sdkwork.Im.Sdk.Generated.Models.CloudCreateUserRequest body)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudUsersCreateResponse201>(ApiPaths.ImPath("/cloud/users"), body, null, null, "application/json");
        }

        /// <summary>
        /// Retrieve an application user
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudUsersRetrieveResponse?> UsersRetrieveAsync(string userId)
        {
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudUsersRetrieveResponse>(ApiPaths.ImPath($"/cloud/users/{SerializePathParameter(userId, new PathParameterSpec("userId", "simple", false))}"));
        }

        /// <summary>
        /// Update an application user
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudUsersUpdateResponse?> UsersUpdateAsync(string userId, Sdkwork.Im.Sdk.Generated.Models.CloudUpdateUserRequest body)
        {
            return await _client.PatchAsync<Sdkwork.Im.Sdk.Generated.Models.CloudUsersUpdateResponse>(ApiPaths.ImPath($"/cloud/users/{SerializePathParameter(userId, new PathParameterSpec("userId", "simple", false))}"), body, null, null, "application/json");
        }

        /// <summary>
        /// Issue an application user login token
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudUsersTokensCreateResponse201?> UsersTokensCreateAsync(string userId, Sdkwork.Im.Sdk.Generated.Models.CloudIssueTokenRequest body)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudUsersTokensCreateResponse201>(ApiPaths.ImPath($"/cloud/users/{SerializePathParameter(userId, new PathParameterSpec("userId", "simple", false))}/tokens"), body, null, null, "application/json");
        }

        /// <summary>
        /// Retrieve an application conversation
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudConversationsRetrieveResponse?> ConversationsRetrieveAsync(string conversationId)
        {
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudConversationsRetrieveResponse>(ApiPaths.ImPath($"/cloud/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}"));
        }

        /// <summary>
        /// List application conversation messages
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudMessagesListResponse?> MessagesListAsync(string conversationId, int? pageSize = null, string? beforeSeq = null, string? afterSeq = null)
        {
            var queryString = BuildQueryString(new[]
            {
                new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
                new QueryParameterSpec("before_seq", beforeSeq, "form", true, false, null),
                new QueryParameterSpec("after_seq", afterSeq, "form", true, false, null),
            });
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudMessagesListResponse>(ApiPaths.AppendQueryString(ApiPaths.ImPath($"/cloud/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/messages"), queryString));
        }

        /// <summary>
        /// Send a message as the application or an application user
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudMessagesCreateResponse201?> MessagesCreateAsync(string conversationId, Sdkwork.Im.Sdk.Generated.Models.CloudSendMessageRequest body)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudMessagesCreateResponse201>(ApiPaths.ImPath($"/cloud/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/messages"), body, null, null, "application/json");
        }

        /// <summary>
        /// Create an application group conversation
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudGroupsCreateResponse201?> GroupsCreateAsync(Sdkwork.Im.Sdk.Generated.Models.CloudCreateGroupConversationRequest body)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudGroupsCreateResponse201>(ApiPaths.ImPath("/cloud/conversations/groups"), body, null, null, "application/json");
        }

        /// <summary>
        /// Retrieve application usage for a calendar month
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudUsageRetrieveResponse?> UsageRetrieveAsync(string? period = null)
        {
            var queryString = BuildQueryString(new[]
            {
                new QueryParameterSpec("period", period, "form", true, false, null),
            });
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudUsageRetrieveResponse>(ApiPaths.AppendQueryString(ApiPaths.ImPath("/cloud/usage"), queryString));
        }

        /// <summary>
        /// Retrieve the current application user
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientMeRetrieveResponse?> ClientMeRetrieveAsync()
        {
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientMeRetrieveResponse>(ApiPaths.ImPath("/cloud/client/me"));
        }

        /// <summary>
        /// Create or reuse a direct conversation
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientDirectConversationsCreateResponse201?> ClientDirectConversationsCreateAsync(Sdkwork.Im.Sdk.Generated.Models.CloudCreateDirectConversationRequest body)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientDirectConversationsCreateResponse201>(ApiPaths.ImPath("/cloud/client/conversations/direct"), body, null, null, "application/json");
        }

        /// <summary>
        /// Create a group conversation
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientGroupConversationsCreateResponse201?> ClientGroupConversationsCreateAsync(Sdkwork.Im.Sdk.Generated.Models.CloudCreateGroupConversationRequest body)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientGroupConversationsCreateResponse201>(ApiPaths.ImPath("/cloud/client/conversations/groups"), body, null, null, "application/json");
        }

        /// <summary>
        /// List the current user inbox
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsListResponse?> ClientConversationsListAsync(int? pageSize = null, string? cursor = null)
        {
            var queryString = BuildQueryString(new[]
            {
                new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
                new QueryParameterSpec("cursor", cursor, "form", true, false, null),
            });
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsListResponse>(ApiPaths.AppendQueryString(ApiPaths.ImPath("/cloud/client/conversations"), queryString));
        }

        /// <summary>
        /// Retrieve a conversation
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsRetrieveResponse?> ClientConversationsRetrieveAsync(string conversationId)
        {
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsRetrieveResponse>(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}"));
        }

        /// <summary>
        /// Update group conversation metadata
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsUpdateResponse?> ClientConversationsUpdateAsync(string conversationId, Sdkwork.Im.Sdk.Generated.Models.CloudUpdateConversationRequest body)
        {
            return await _client.PatchAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsUpdateResponse>(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}"), body, null, null, "application/json");
        }

        /// <summary>
        /// List conversation history
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientMessagesListResponse?> ClientMessagesListAsync(string conversationId, int? pageSize = null, string? beforeSeq = null, string? afterSeq = null)
        {
            var queryString = BuildQueryString(new[]
            {
                new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
                new QueryParameterSpec("before_seq", beforeSeq, "form", true, false, null),
                new QueryParameterSpec("after_seq", afterSeq, "form", true, false, null),
            });
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientMessagesListResponse>(ApiPaths.AppendQueryString(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/messages"), queryString));
        }

        /// <summary>
        /// Send a message as the current user
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientMessagesCreateResponse201?> ClientMessagesCreateAsync(string conversationId, Sdkwork.Im.Sdk.Generated.Models.CloudSendMessageRequest body)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientMessagesCreateResponse201>(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/messages"), body, null, null, "application/json");
        }

        /// <summary>
        /// Edit a message sent by the current user
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientMessagesUpdateResponse?> ClientMessagesUpdateAsync(string conversationId, string messageId, Sdkwork.Im.Sdk.Generated.Models.CloudEditMessageRequest body)
        {
            return await _client.PatchAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientMessagesUpdateResponse>(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/messages/{SerializePathParameter(messageId, new PathParameterSpec("messageId", "simple", false))}"), body, null, null, "application/json");
        }

        /// <summary>
        /// Recall a message
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientMessagesRecallResponse?> ClientMessagesRecallAsync(string conversationId, string messageId)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientMessagesRecallResponse>(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/messages/{SerializePathParameter(messageId, new PathParameterSpec("messageId", "simple", false))}/recall"), null);
        }

        /// <summary>
        /// Mark a conversation read through a sequence
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsReadResponse?> ClientConversationsReadAsync(string conversationId, Sdkwork.Im.Sdk.Generated.Models.CloudMarkReadRequest body)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsReadResponse>(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/read"), body, null, null, "application/json");
        }

        /// <summary>
        /// List conversation members
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientMembersListResponse?> ClientMembersListAsync(string conversationId, int? pageSize = null, string? cursor = null)
        {
            var queryString = BuildQueryString(new[]
            {
                new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
                new QueryParameterSpec("cursor", cursor, "form", true, false, null),
            });
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientMembersListResponse>(ApiPaths.AppendQueryString(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/members"), queryString));
        }

        /// <summary>
        /// Add group conversation members
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientMembersCreateResponse201?> ClientMembersCreateAsync(string conversationId, Sdkwork.Im.Sdk.Generated.Models.CloudAddMembersRequest body)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientMembersCreateResponse201>(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/members"), body, null, null, "application/json");
        }

        /// <summary>
        /// Remove a group conversation member
        /// </summary>
        public async Task ClientMembersDeleteAsync(string conversationId, string userId)
        {
            await _client.DeleteAsync<object>(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/members/{SerializePathParameter(userId, new PathParameterSpec("userId", "simple", false))}"));
        }

        /// <summary>
        /// Update a conversation member
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientMembersUpdateResponse?> ClientMembersUpdateAsync(string conversationId, string userId, Sdkwork.Im.Sdk.Generated.Models.CloudUpdateMemberRequest body)
        {
            return await _client.PatchAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientMembersUpdateResponse>(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/members/{SerializePathParameter(userId, new PathParameterSpec("userId", "simple", false))}"), body, null, null, "application/json");
        }

        /// <summary>
        /// Leave a conversation
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsLeaveResponse?> ClientConversationsLeaveAsync(string conversationId)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsLeaveResponse>(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/leave"), null);
        }

        /// <summary>
        /// Dissolve a group conversation
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsDissolveResponse?> ClientConversationsDissolveAsync(string conversationId)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsDissolveResponse>(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/dissolve"), null);
        }

        /// <summary>
        /// Transfer group ownership
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsTransferResponse?> ClientConversationsTransferAsync(string conversationId, Sdkwork.Im.Sdk.Generated.Models.CloudTransferOwnerRequest body)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsTransferResponse>(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/transfer"), body, null, null, "application/json");
        }

        /// <summary>
        /// Update per-user conversation preferences
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsPreferencesUpdateResponse?> ClientConversationsPreferencesUpdateAsync(string conversationId, Sdkwork.Im.Sdk.Generated.Models.CloudConversationPreferencesRequest body)
        {
            return await _client.PutAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientConversationsPreferencesUpdateResponse>(ApiPaths.ImPath($"/cloud/client/conversations/{SerializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false))}/preferences"), body, null, null, "application/json");
        }

        /// <summary>
        /// List per-user sync events after a sequence
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientSyncListResponse?> ClientSyncListAsync(string? since = null, int? pageSize = null)
        {
            var queryString = BuildQueryString(new[]
            {
                new QueryParameterSpec("since", since, "form", true, false, null),
                new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            });
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientSyncListResponse>(ApiPaths.AppendQueryString(ApiPaths.ImPath("/cloud/client/sync"), queryString));
        }

        /// <summary>
        /// List the current user devices
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientMeDevicesListResponse?> ClientMeDevicesListAsync()
        {
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientMeDevicesListResponse>(ApiPaths.ImPath("/cloud/client/me/devices"));
        }

        /// <summary>
        /// Revoke a user device and its sessions
        /// </summary>
        public async Task ClientMeDevicesDeleteAsync(string deviceId)
        {
            await _client.DeleteAsync<object>(ApiPaths.ImPath($"/cloud/client/me/devices/{SerializePathParameter(deviceId, new PathParameterSpec("deviceId", "simple", false))}"));
        }

        /// <summary>
        /// Revoke a user session
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientSessionsRevokeResponse?> ClientSessionsRevokeAsync(string sessionId)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientSessionsRevokeResponse>(ApiPaths.ImPath($"/cloud/client/sessions/{SerializePathParameter(sessionId, new PathParameterSpec("sessionId", "simple", false))}/revoke"), null);
        }

        /// <summary>
        /// Revoke the current user session
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientLogoutResponse?> ClientLogoutAsync()
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientLogoutResponse>(ApiPaths.ImPath("/cloud/client/logout"), null);
        }

        /// <summary>
        /// List application game rooms
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudGameRoomsListResponse?> GameRoomsListAsync(int? pageSize = null, string? cursor = null, string? status = null)
        {
            var queryString = BuildQueryString(new[]
            {
                new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
                new QueryParameterSpec("cursor", cursor, "form", true, false, null),
                new QueryParameterSpec("status", status, "form", true, false, null),
            });
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudGameRoomsListResponse>(ApiPaths.AppendQueryString(ApiPaths.ImPath("/cloud/game_rooms"), queryString));
        }

        /// <summary>
        /// Create an application game room
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudGameRoomsCreateResponse201?> GameRoomsCreateAsync(Sdkwork.Im.Sdk.Generated.Models.CloudCreateGameRoomRequest body)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudGameRoomsCreateResponse201>(ApiPaths.ImPath("/cloud/game_rooms"), body, null, null, "application/json");
        }

        /// <summary>
        /// Retrieve an application game room
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudGameRoomsRetrieveResponse?> GameRoomsRetrieveAsync(string roomId)
        {
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudGameRoomsRetrieveResponse>(ApiPaths.ImPath($"/cloud/game_rooms/{SerializePathParameter(roomId, new PathParameterSpec("roomId", "simple", false))}"));
        }

        /// <summary>
        /// Update an application game room
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudGameRoomsUpdateResponse?> GameRoomsUpdateAsync(string roomId, Sdkwork.Im.Sdk.Generated.Models.CloudUpdateGameRoomRequest body)
        {
            return await _client.PatchAsync<Sdkwork.Im.Sdk.Generated.Models.CloudGameRoomsUpdateResponse>(ApiPaths.ImPath($"/cloud/game_rooms/{SerializePathParameter(roomId, new PathParameterSpec("roomId", "simple", false))}"), body, null, null, "application/json");
        }

        /// <summary>
        /// Dissolve an application game room
        /// </summary>
        public async Task GameRoomsDeleteAsync(string roomId)
        {
            await _client.DeleteAsync<object>(ApiPaths.ImPath($"/cloud/game_rooms/{SerializePathParameter(roomId, new PathParameterSpec("roomId", "simple", false))}"));
        }

        /// <summary>
        /// List active application game rooms
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientGameRoomsListResponse?> ClientGameRoomsListAsync(int? pageSize = null, string? cursor = null)
        {
            var queryString = BuildQueryString(new[]
            {
                new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
                new QueryParameterSpec("cursor", cursor, "form", true, false, null),
            });
            return await _client.GetAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientGameRoomsListResponse>(ApiPaths.AppendQueryString(ApiPaths.ImPath("/cloud/client/game_rooms"), queryString));
        }

        /// <summary>
        /// Join a game room
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientGameRoomsJoinResponse?> ClientGameRoomsJoinAsync(string roomId)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientGameRoomsJoinResponse>(ApiPaths.ImPath($"/cloud/client/game_rooms/{SerializePathParameter(roomId, new PathParameterSpec("roomId", "simple", false))}/join"), null);
        }

        /// <summary>
        /// Leave a game room
        /// </summary>
        public async Task<Sdkwork.Im.Sdk.Generated.Models.CloudClientGameRoomsLeaveResponse?> ClientGameRoomsLeaveAsync(string roomId)
        {
            return await _client.PostAsync<Sdkwork.Im.Sdk.Generated.Models.CloudClientGameRoomsLeaveResponse>(ApiPaths.ImPath($"/cloud/client/game_rooms/{SerializePathParameter(roomId, new PathParameterSpec("roomId", "simple", false))}/leave"), null);
        }

        private sealed record PathParameterSpec(string Name, string Style, bool Explode);

        private static string SerializePathParameter(object? value, PathParameterSpec spec)
        {
            if (value is null)
            {
                return string.Empty;
            }
            var style = string.IsNullOrWhiteSpace(spec.Style) ? "simple" : spec.Style;
            if (value is System.Collections.IDictionary dictionary)
            {
                return SerializePathObject(spec.Name, dictionary, style, spec.Explode);
            }
            if (value is System.Collections.IEnumerable enumerable && value is not string)
            {
                return SerializePathArray(spec.Name, enumerable, style, spec.Explode);
            }
            return PathPrimitivePrefix(spec.Name, style) + Uri.EscapeDataString(value.ToString() ?? string.Empty);
        }

        private static string SerializePathArray(string name, System.Collections.IEnumerable values, string style, bool explode)
        {
            var serialized = new List<string>();
            foreach (var item in values)
            {
                if (item is not null)
                {
                    serialized.Add(Uri.EscapeDataString(item.ToString() ?? string.Empty));
                }
            }
            if (serialized.Count == 0)
            {
                return PathPrefix(name, style);
            }
            if (style == "matrix")
            {
                if (explode)
                {
                    var parts = new List<string>();
                    foreach (var item in serialized)
                    {
                        parts.Add(";" + name + "=" + item);
                    }
                    return string.Join(string.Empty, parts);
                }
                return ";" + name + "=" + string.Join(",", serialized);
            }
            var separator = explode ? "." : ",";
            return PathPrefix(name, style) + string.Join(separator, serialized);
        }

        private static string SerializePathObject(string name, System.Collections.IDictionary values, string style, bool explode)
        {
            var entries = new List<string>();
            var exploded = new List<string>();
            foreach (System.Collections.DictionaryEntry item in values)
            {
                if (item.Value is null)
                {
                    continue;
                }
                var escapedKey = Uri.EscapeDataString(item.Key.ToString() ?? string.Empty);
                var escapedValue = Uri.EscapeDataString(item.Value.ToString() ?? string.Empty);
                if (explode)
                {
                    exploded.Add(style == "matrix" ? ";" + escapedKey + "=" + escapedValue : escapedKey + "=" + escapedValue);
                }
                else
                {
                    entries.Add(escapedKey);
                    entries.Add(escapedValue);
                }
            }
            if (style == "matrix")
            {
                return explode ? string.Join(string.Empty, exploded) : ";" + name + "=" + string.Join(",", entries);
            }
            if (explode)
            {
                var separator = style == "label" ? "." : ",";
                return PathPrefix(name, style) + string.Join(separator, exploded);
            }
            return PathPrefix(name, style) + string.Join(",", entries);
        }

        private static string PathPrefix(string name, string style)
        {
            return style switch
            {
                "label" => ".",
                "matrix" => ";" + name,
                _ => string.Empty,
            };
        }

        private static string PathPrimitivePrefix(string name, string style)
        {
            return style == "matrix" ? ";" + name + "=" : PathPrefix(name, style);
        }

        private sealed record QueryParameterSpec(
            string Name,
            object? Value,
            string Style,
            bool Explode,
            bool AllowReserved,
            string? ContentType);

        private static string BuildQueryString(IEnumerable<QueryParameterSpec> parameters)
        {
            var pairs = new List<string>();
            foreach (var parameter in parameters)
            {
                AppendSerializedParameter(pairs, parameter);
            }
            return string.Join("&", pairs);
        }

        private static void AppendSerializedParameter(List<string> pairs, QueryParameterSpec parameter)
        {
            if (parameter.Value is null)
            {
                return;
            }

            if (!string.IsNullOrWhiteSpace(parameter.ContentType))
            {
                var json = System.Text.Json.JsonSerializer.Serialize(parameter.Value);
                pairs.Add(Uri.EscapeDataString(parameter.Name) + "=" + EncodeQueryValue(json, parameter.AllowReserved));
                return;
            }

            var style = string.IsNullOrWhiteSpace(parameter.Style) ? "form" : parameter.Style;
            if (style == "deepObject" && parameter.Value is System.Collections.IDictionary deepObject)
            {
                AppendDeepObjectParameter(pairs, parameter.Name, deepObject, parameter.AllowReserved);
            }
            else if (parameter.Value is System.Collections.IEnumerable enumerable && parameter.Value is not string && parameter.Value is not System.Collections.IDictionary)
            {
                AppendArrayParameter(pairs, parameter.Name, enumerable, style, parameter.Explode, parameter.AllowReserved);
            }
            else if (parameter.Value is System.Collections.IDictionary dictionary)
            {
                AppendObjectParameter(pairs, parameter.Name, dictionary, style, parameter.Explode, parameter.AllowReserved);
            }
            else
            {
                pairs.Add(Uri.EscapeDataString(parameter.Name) + "=" + EncodeQueryValue(parameter.Value.ToString() ?? string.Empty, parameter.AllowReserved));
            }
        }

        private static void AppendArrayParameter(List<string> pairs, string name, System.Collections.IEnumerable values, string style, bool explode, bool allowReserved)
        {
            var serialized = new List<string>();
            foreach (var item in values)
            {
                if (item is not null)
                {
                    serialized.Add(item.ToString() ?? string.Empty);
                }
            }
            if (serialized.Count == 0)
            {
                return;
            }
            if (style == "form" && explode)
            {
                foreach (var item in serialized)
                {
                    pairs.Add(Uri.EscapeDataString(name) + "=" + EncodeQueryValue(item, allowReserved));
                }
                return;
            }
            pairs.Add(Uri.EscapeDataString(name) + "=" + EncodeQueryValue(string.Join(",", serialized), allowReserved));
        }

        private static void AppendObjectParameter(List<string> pairs, string name, System.Collections.IDictionary values, string style, bool explode, bool allowReserved)
        {
            var serialized = new List<string>();
            foreach (System.Collections.DictionaryEntry item in values)
            {
                if (item.Value is null)
                {
                    continue;
                }
                if (style == "form" && explode)
                {
                    pairs.Add(Uri.EscapeDataString(item.Key.ToString() ?? string.Empty) + "=" + EncodeQueryValue(item.Value.ToString() ?? string.Empty, allowReserved));
                }
                else
                {
                    serialized.Add(item.Key.ToString() ?? string.Empty);
                    serialized.Add(item.Value.ToString() ?? string.Empty);
                }
            }
            if (serialized.Count > 0)
            {
                pairs.Add(Uri.EscapeDataString(name) + "=" + EncodeQueryValue(string.Join(",", serialized), allowReserved));
            }
        }

        private static void AppendDeepObjectParameter(List<string> pairs, string name, System.Collections.IDictionary values, bool allowReserved)
        {
            foreach (System.Collections.DictionaryEntry item in values)
            {
                if (item.Value is not null)
                {
                    pairs.Add(Uri.EscapeDataString(name + "[" + item.Key + "]") + "=" + EncodeQueryValue(item.Value.ToString() ?? string.Empty, allowReserved));
                }
            }
        }

        private static string EncodeQueryValue(string value, bool allowReserved)
        {
            var encoded = Uri.EscapeDataString(value);
            if (!allowReserved)
            {
                return encoded;
            }
            return encoded
                .Replace("%3A", ":").Replace("%2F", "/").Replace("%3F", "?").Replace("%23", "#")
                .Replace("%5B", "[").Replace("%5D", "]").Replace("%40", "@").Replace("%21", "!")
                .Replace("%24", "$").Replace("%26", "&").Replace("%27", "'").Replace("%28", "(")
                .Replace("%29", ")").Replace("%2A", "*").Replace("%2B", "+").Replace("%2C", ",")
                .Replace("%3B", ";").Replace("%3D", "=");
        }

    }
}
