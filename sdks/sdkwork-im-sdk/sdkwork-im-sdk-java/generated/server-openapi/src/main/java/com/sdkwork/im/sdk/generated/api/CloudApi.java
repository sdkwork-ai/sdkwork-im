package com.sdkwork.im.sdk.generated.api;

import com.fasterxml.jackson.core.type.TypeReference;
import com.sdkwork.im.sdk.generated.http.HttpClient;
import com.sdkwork.im.sdk.generated.model.*;
import java.util.List;
import java.util.Map;

public class CloudApi {
    private final HttpClient client;

    public CloudApi(HttpClient client) {
        this.client = client;
    }

    /** List application users */
    public CloudUsersListResponse usersList(Integer pageSize, String cursor, String status) throws Exception {
        String query = buildQueryString(List.of(
            new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            new QueryParameterSpec("cursor", cursor, "form", true, false, null),
            new QueryParameterSpec("status", status, "form", true, false, null)
        ));
        Object raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/users"), query));
        return client.convertValue(raw, new TypeReference<CloudUsersListResponse>() {});
    }

    /** Create an application user */
    public CloudUsersCreateResponse201 usersCreate(CloudCreateUserRequest body) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/users"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudUsersCreateResponse201>() {});
    }

    /** Retrieve an application user */
    public CloudUsersRetrieveResponse usersRetrieve(String userId) throws Exception {
        Object raw = client.get(ApiPaths.imPath("/cloud/users/" + serializePathParameter(userId, new PathParameterSpec("userId", "simple", false)) + ""));
        return client.convertValue(raw, new TypeReference<CloudUsersRetrieveResponse>() {});
    }

    /** Update an application user */
    public CloudUsersUpdateResponse usersUpdate(String userId, CloudUpdateUserRequest body) throws Exception {
        Object raw = client.patch(ApiPaths.imPath("/cloud/users/" + serializePathParameter(userId, new PathParameterSpec("userId", "simple", false)) + ""), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudUsersUpdateResponse>() {});
    }

    /** Issue an application user login token */
    public CloudUsersTokensCreateResponse201 usersTokensCreate(String userId, CloudIssueTokenRequest body) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/users/" + serializePathParameter(userId, new PathParameterSpec("userId", "simple", false)) + "/tokens"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudUsersTokensCreateResponse201>() {});
    }

    /** Retrieve an application conversation */
    public CloudConversationsRetrieveResponse conversationsRetrieve(String conversationId) throws Exception {
        Object raw = client.get(ApiPaths.imPath("/cloud/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + ""));
        return client.convertValue(raw, new TypeReference<CloudConversationsRetrieveResponse>() {});
    }

    /** List application conversation messages */
    public CloudMessagesListResponse messagesList(String conversationId, Integer pageSize, String beforeSeq, String afterSeq) throws Exception {
        String query = buildQueryString(List.of(
            new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            new QueryParameterSpec("before_seq", beforeSeq, "form", true, false, null),
            new QueryParameterSpec("after_seq", afterSeq, "form", true, false, null)
        ));
        Object raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/messages"), query));
        return client.convertValue(raw, new TypeReference<CloudMessagesListResponse>() {});
    }

    /** Send a message as the application or an application user */
    public CloudMessagesCreateResponse201 messagesCreate(String conversationId, CloudSendMessageRequest body) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/messages"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudMessagesCreateResponse201>() {});
    }

    /** Create an application group conversation */
    public CloudGroupsCreateResponse201 groupsCreate(CloudCreateGroupConversationRequest body) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/conversations/groups"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudGroupsCreateResponse201>() {});
    }

    /** Retrieve application usage for a calendar month */
    public CloudUsageRetrieveResponse usageRetrieve(String period) throws Exception {
        String query = buildQueryString(List.of(
            new QueryParameterSpec("period", period, "form", true, false, null)
        ));
        Object raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/usage"), query));
        return client.convertValue(raw, new TypeReference<CloudUsageRetrieveResponse>() {});
    }

    /** Retrieve the current application user */
    public CloudClientMeRetrieveResponse clientMeRetrieve() throws Exception {
        Object raw = client.get(ApiPaths.imPath("/cloud/client/me"));
        return client.convertValue(raw, new TypeReference<CloudClientMeRetrieveResponse>() {});
    }

    /** Create or reuse a direct conversation */
    public CloudClientDirectConversationsCreateResponse201 clientDirectConversationsCreate(CloudCreateDirectConversationRequest body) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/client/conversations/direct"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudClientDirectConversationsCreateResponse201>() {});
    }

    /** Create a group conversation */
    public CloudClientGroupConversationsCreateResponse201 clientGroupConversationsCreate(CloudCreateGroupConversationRequest body) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/client/conversations/groups"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudClientGroupConversationsCreateResponse201>() {});
    }

    /** List the current user inbox */
    public CloudClientConversationsListResponse clientConversationsList(Integer pageSize, String cursor) throws Exception {
        String query = buildQueryString(List.of(
            new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            new QueryParameterSpec("cursor", cursor, "form", true, false, null)
        ));
        Object raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/conversations"), query));
        return client.convertValue(raw, new TypeReference<CloudClientConversationsListResponse>() {});
    }

    /** Retrieve a conversation */
    public CloudClientConversationsRetrieveResponse clientConversationsRetrieve(String conversationId) throws Exception {
        Object raw = client.get(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + ""));
        return client.convertValue(raw, new TypeReference<CloudClientConversationsRetrieveResponse>() {});
    }

    /** Update group conversation metadata */
    public CloudClientConversationsUpdateResponse clientConversationsUpdate(String conversationId, CloudUpdateConversationRequest body) throws Exception {
        Object raw = client.patch(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + ""), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudClientConversationsUpdateResponse>() {});
    }

    /** List conversation history */
    public CloudClientMessagesListResponse clientMessagesList(String conversationId, Integer pageSize, String beforeSeq, String afterSeq) throws Exception {
        String query = buildQueryString(List.of(
            new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            new QueryParameterSpec("before_seq", beforeSeq, "form", true, false, null),
            new QueryParameterSpec("after_seq", afterSeq, "form", true, false, null)
        ));
        Object raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/messages"), query));
        return client.convertValue(raw, new TypeReference<CloudClientMessagesListResponse>() {});
    }

    /** Send a message as the current user */
    public CloudClientMessagesCreateResponse201 clientMessagesCreate(String conversationId, CloudSendMessageRequest body) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/messages"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudClientMessagesCreateResponse201>() {});
    }

    /** Edit a message sent by the current user */
    public CloudClientMessagesUpdateResponse clientMessagesUpdate(String conversationId, String messageId, CloudEditMessageRequest body) throws Exception {
        Object raw = client.patch(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/messages/" + serializePathParameter(messageId, new PathParameterSpec("messageId", "simple", false)) + ""), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudClientMessagesUpdateResponse>() {});
    }

    /** Recall a message */
    public CloudClientMessagesRecallResponse clientMessagesRecall(String conversationId, String messageId) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/messages/" + serializePathParameter(messageId, new PathParameterSpec("messageId", "simple", false)) + "/recall"), null);
        return client.convertValue(raw, new TypeReference<CloudClientMessagesRecallResponse>() {});
    }

    /** Mark a conversation read through a sequence */
    public CloudClientConversationsReadResponse clientConversationsRead(String conversationId, CloudMarkReadRequest body) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/read"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudClientConversationsReadResponse>() {});
    }

    /** List conversation members */
    public CloudClientMembersListResponse clientMembersList(String conversationId, Integer pageSize, String cursor) throws Exception {
        String query = buildQueryString(List.of(
            new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            new QueryParameterSpec("cursor", cursor, "form", true, false, null)
        ));
        Object raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/members"), query));
        return client.convertValue(raw, new TypeReference<CloudClientMembersListResponse>() {});
    }

    /** Add group conversation members */
    public CloudClientMembersCreateResponse201 clientMembersCreate(String conversationId, CloudAddMembersRequest body) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/members"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudClientMembersCreateResponse201>() {});
    }

    /** Remove a group conversation member */
    public Void clientMembersDelete(String conversationId, String userId) throws Exception {
        client.delete(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/members/" + serializePathParameter(userId, new PathParameterSpec("userId", "simple", false)) + ""));
        return null;
    }

    /** Update a conversation member */
    public CloudClientMembersUpdateResponse clientMembersUpdate(String conversationId, String userId, CloudUpdateMemberRequest body) throws Exception {
        Object raw = client.patch(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/members/" + serializePathParameter(userId, new PathParameterSpec("userId", "simple", false)) + ""), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudClientMembersUpdateResponse>() {});
    }

    /** Leave a conversation */
    public CloudClientConversationsLeaveResponse clientConversationsLeave(String conversationId) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/leave"), null);
        return client.convertValue(raw, new TypeReference<CloudClientConversationsLeaveResponse>() {});
    }

    /** Dissolve a group conversation */
    public CloudClientConversationsDissolveResponse clientConversationsDissolve(String conversationId) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/dissolve"), null);
        return client.convertValue(raw, new TypeReference<CloudClientConversationsDissolveResponse>() {});
    }

    /** Transfer group ownership */
    public CloudClientConversationsTransferResponse clientConversationsTransfer(String conversationId, CloudTransferOwnerRequest body) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/transfer"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudClientConversationsTransferResponse>() {});
    }

    /** Update per-user conversation preferences */
    public CloudClientConversationsPreferencesUpdateResponse clientConversationsPreferencesUpdate(String conversationId, CloudConversationPreferencesRequest body) throws Exception {
        Object raw = client.put(ApiPaths.imPath("/cloud/client/conversations/" + serializePathParameter(conversationId, new PathParameterSpec("conversationId", "simple", false)) + "/preferences"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudClientConversationsPreferencesUpdateResponse>() {});
    }

    /** List per-user sync events after a sequence */
    public CloudClientSyncListResponse clientSyncList(String since, Integer pageSize) throws Exception {
        String query = buildQueryString(List.of(
            new QueryParameterSpec("since", since, "form", true, false, null),
            new QueryParameterSpec("page_size", pageSize, "form", true, false, null)
        ));
        Object raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/sync"), query));
        return client.convertValue(raw, new TypeReference<CloudClientSyncListResponse>() {});
    }

    /** List the current user devices */
    public CloudClientMeDevicesListResponse clientMeDevicesList() throws Exception {
        Object raw = client.get(ApiPaths.imPath("/cloud/client/me/devices"));
        return client.convertValue(raw, new TypeReference<CloudClientMeDevicesListResponse>() {});
    }

    /** Revoke a user device and its sessions */
    public Void clientMeDevicesDelete(String deviceId) throws Exception {
        client.delete(ApiPaths.imPath("/cloud/client/me/devices/" + serializePathParameter(deviceId, new PathParameterSpec("deviceId", "simple", false)) + ""));
        return null;
    }

    /** Revoke a user session */
    public CloudClientSessionsRevokeResponse clientSessionsRevoke(String sessionId) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/client/sessions/" + serializePathParameter(sessionId, new PathParameterSpec("sessionId", "simple", false)) + "/revoke"), null);
        return client.convertValue(raw, new TypeReference<CloudClientSessionsRevokeResponse>() {});
    }

    /** Revoke the current user session */
    public CloudClientLogoutResponse clientLogout() throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/client/logout"), null);
        return client.convertValue(raw, new TypeReference<CloudClientLogoutResponse>() {});
    }

    /** List application game rooms */
    public CloudGameRoomsListResponse gameRoomsList(Integer pageSize, String cursor, String status) throws Exception {
        String query = buildQueryString(List.of(
            new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            new QueryParameterSpec("cursor", cursor, "form", true, false, null),
            new QueryParameterSpec("status", status, "form", true, false, null)
        ));
        Object raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/game_rooms"), query));
        return client.convertValue(raw, new TypeReference<CloudGameRoomsListResponse>() {});
    }

    /** Create an application game room */
    public CloudGameRoomsCreateResponse201 gameRoomsCreate(CloudCreateGameRoomRequest body) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/game_rooms"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudGameRoomsCreateResponse201>() {});
    }

    /** Retrieve an application game room */
    public CloudGameRoomsRetrieveResponse gameRoomsRetrieve(String roomId) throws Exception {
        Object raw = client.get(ApiPaths.imPath("/cloud/game_rooms/" + serializePathParameter(roomId, new PathParameterSpec("roomId", "simple", false)) + ""));
        return client.convertValue(raw, new TypeReference<CloudGameRoomsRetrieveResponse>() {});
    }

    /** Update an application game room */
    public CloudGameRoomsUpdateResponse gameRoomsUpdate(String roomId, CloudUpdateGameRoomRequest body) throws Exception {
        Object raw = client.patch(ApiPaths.imPath("/cloud/game_rooms/" + serializePathParameter(roomId, new PathParameterSpec("roomId", "simple", false)) + ""), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudGameRoomsUpdateResponse>() {});
    }

    /** Dissolve an application game room */
    public Void gameRoomsDelete(String roomId) throws Exception {
        client.delete(ApiPaths.imPath("/cloud/game_rooms/" + serializePathParameter(roomId, new PathParameterSpec("roomId", "simple", false)) + ""));
        return null;
    }

    /** List active application game rooms */
    public CloudClientGameRoomsListResponse clientGameRoomsList(Integer pageSize, String cursor) throws Exception {
        String query = buildQueryString(List.of(
            new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            new QueryParameterSpec("cursor", cursor, "form", true, false, null)
        ));
        Object raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/game_rooms"), query));
        return client.convertValue(raw, new TypeReference<CloudClientGameRoomsListResponse>() {});
    }

    /** Join a game room */
    public CloudClientGameRoomsJoinResponse clientGameRoomsJoin(String roomId) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/client/game_rooms/" + serializePathParameter(roomId, new PathParameterSpec("roomId", "simple", false)) + "/join"), null);
        return client.convertValue(raw, new TypeReference<CloudClientGameRoomsJoinResponse>() {});
    }

    /** Leave a game room */
    public CloudClientGameRoomsLeaveResponse clientGameRoomsLeave(String roomId) throws Exception {
        Object raw = client.post(ApiPaths.imPath("/cloud/client/game_rooms/" + serializePathParameter(roomId, new PathParameterSpec("roomId", "simple", false)) + "/leave"), null);
        return client.convertValue(raw, new TypeReference<CloudClientGameRoomsLeaveResponse>() {});
    }

    private record PathParameterSpec(String name, String style, boolean explode) {}

    private static String serializePathParameter(Object value, PathParameterSpec spec) {
        if (value == null) {
            return "";
        }
        String style = spec.style() == null || spec.style().isBlank() ? "simple" : spec.style();
        if (value instanceof Iterable<?> iterable) {
            return serializePathArray(spec.name(), iterable, style, spec.explode());
        }
        if (value instanceof Map<?, ?> map) {
            return serializePathObject(spec.name(), map, style, spec.explode());
        }
        return pathPrimitivePrefix(spec.name(), style) + pathEncode(String.valueOf(value));
    }

    private static String serializePathArray(String name, Iterable<?> values, String style, boolean explode) {
        List<String> serialized = new java.util.ArrayList<>();
        for (Object item : values) {
            if (item != null) {
                serialized.add(pathEncode(String.valueOf(item)));
            }
        }
        if (serialized.isEmpty()) {
            return pathPrefix(name, style);
        }
        if ("matrix".equals(style)) {
            if (explode) {
                List<String> parts = new java.util.ArrayList<>();
                for (String item : serialized) {
                    parts.add(";" + name + "=" + item);
                }
                return String.join("", parts);
            }
            return ";" + name + "=" + String.join(",", serialized);
        }
        String separator = explode ? "." : ",";
        return pathPrefix(name, style) + String.join(separator, serialized);
    }

    private static String serializePathObject(String name, Map<?, ?> values, String style, boolean explode) {
        List<String> entries = new java.util.ArrayList<>();
        List<String> exploded = new java.util.ArrayList<>();
        values.forEach((key, value) -> {
            if (value == null) {
                return;
            }
            String escapedKey = pathEncode(String.valueOf(key));
            String escapedValue = pathEncode(String.valueOf(value));
            if (explode) {
                if ("matrix".equals(style)) {
                    exploded.add(";" + escapedKey + "=" + escapedValue);
                } else {
                    exploded.add(escapedKey + "=" + escapedValue);
                }
            } else {
                entries.add(escapedKey);
                entries.add(escapedValue);
            }
        });
        if ("matrix".equals(style)) {
            if (explode) {
                return String.join("", exploded);
            }
            return ";" + name + "=" + String.join(",", entries);
        }
        if (explode) {
            String separator = "label".equals(style) ? "." : ",";
            return pathPrefix(name, style) + String.join(separator, exploded);
        }
        return pathPrefix(name, style) + String.join(",", entries);
    }

    private static String pathPrefix(String name, String style) {
        if ("label".equals(style)) {
            return ".";
        }
        if ("matrix".equals(style)) {
            return ";" + name;
        }
        return "";
    }

    private static String pathPrimitivePrefix(String name, String style) {
        if ("matrix".equals(style)) {
            return ";" + name + "=";
        }
        return pathPrefix(name, style);
    }

    private static String pathEncode(String value) {
        return java.net.URLEncoder.encode(value, java.nio.charset.StandardCharsets.UTF_8).replace("+", "%20");
    }

    private record QueryParameterSpec(String name, Object value, String style, boolean explode, boolean allowReserved, String contentType) {}

    private static String buildQueryString(List<QueryParameterSpec> parameters) throws Exception {
        List<String> pairs = new java.util.ArrayList<>();
        for (QueryParameterSpec parameter : parameters) {
            appendSerializedParameter(pairs, parameter);
        }
        return String.join("&", pairs);
    }

    private static void appendSerializedParameter(List<String> pairs, QueryParameterSpec parameter) throws Exception {
        if (parameter.value() == null) {
            return;
        }
        if (parameter.contentType() != null && !parameter.contentType().isBlank()) {
            String json = clientObjectMapper().writeValueAsString(parameter.value());
            pairs.add(urlEncode(parameter.name()) + "=" + encodeQueryValue(json, parameter.allowReserved()));
            return;
        }

        String style = parameter.style() == null || parameter.style().isBlank() ? "form" : parameter.style();
        Object value = parameter.value();
        if ("deepObject".equals(style) && value instanceof Map<?, ?> map) {
            appendDeepObjectParameter(pairs, parameter.name(), map, parameter.allowReserved());
        } else if (value instanceof Iterable<?> iterable) {
            appendArrayParameter(pairs, parameter.name(), iterable, style, parameter.explode(), parameter.allowReserved());
        } else if (value instanceof Map<?, ?> map) {
            appendObjectParameter(pairs, parameter.name(), map, style, parameter.explode(), parameter.allowReserved());
        } else {
            pairs.add(urlEncode(parameter.name()) + "=" + encodeQueryValue(String.valueOf(value), parameter.allowReserved()));
        }
    }

    private static void appendArrayParameter(List<String> pairs, String name, Iterable<?> values, String style, boolean explode, boolean allowReserved) {
        List<String> serialized = new java.util.ArrayList<>();
        for (Object item : values) {
            if (item != null) {
                serialized.add(String.valueOf(item));
            }
        }
        if (serialized.isEmpty()) {
            return;
        }
        if ("form".equals(style) && explode) {
            for (String item : serialized) {
                pairs.add(urlEncode(name) + "=" + encodeQueryValue(item, allowReserved));
            }
            return;
        }
        pairs.add(urlEncode(name) + "=" + encodeQueryValue(String.join(",", serialized), allowReserved));
    }

    private static void appendObjectParameter(List<String> pairs, String name, Map<?, ?> values, String style, boolean explode, boolean allowReserved) {
        List<String> serialized = new java.util.ArrayList<>();
        values.forEach((key, value) -> {
            if (value == null) {
                return;
            }
            if ("form".equals(style) && explode) {
                pairs.add(urlEncode(String.valueOf(key)) + "=" + encodeQueryValue(String.valueOf(value), allowReserved));
            } else {
                serialized.add(String.valueOf(key));
                serialized.add(String.valueOf(value));
            }
        });
        if (!serialized.isEmpty()) {
            pairs.add(urlEncode(name) + "=" + encodeQueryValue(String.join(",", serialized), allowReserved));
        }
    }

    private static void appendDeepObjectParameter(List<String> pairs, String name, Map<?, ?> values, boolean allowReserved) {
        values.forEach((key, value) -> {
            if (value != null) {
                pairs.add(urlEncode(name + "[" + key + "]") + "=" + encodeQueryValue(String.valueOf(value), allowReserved));
            }
        });
    }

    private static String encodeQueryValue(String value, boolean allowReserved) {
        String encoded = urlEncode(value);
        if (!allowReserved) {
            return encoded;
        }
        return encoded
            .replace("%3A", ":").replace("%2F", "/").replace("%3F", "?").replace("%23", "#")
            .replace("%5B", "[").replace("%5D", "]").replace("%40", "@").replace("%21", "!")
            .replace("%24", "$").replace("%26", "&").replace("%27", "'").replace("%28", "(")
            .replace("%29", ")").replace("%2A", "*").replace("%2B", "+").replace("%2C", ",")
            .replace("%3B", ";").replace("%3D", "=");
    }

    private static com.fasterxml.jackson.databind.ObjectMapper clientObjectMapper() {
        return new com.fasterxml.jackson.databind.ObjectMapper();
    }


    private static String urlEncode(String value) {
        return java.net.URLEncoder.encode(value, java.nio.charset.StandardCharsets.UTF_8);
    }
}
