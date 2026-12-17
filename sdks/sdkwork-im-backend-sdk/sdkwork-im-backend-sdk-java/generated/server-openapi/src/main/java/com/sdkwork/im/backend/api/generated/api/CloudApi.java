package com.sdkwork.im.backend.api.generated.api;

import com.fasterxml.jackson.core.type.TypeReference;
import com.sdkwork.im.backend.api.generated.http.HttpClient;
import com.sdkwork.im.backend.api.generated.model.*;
import java.util.List;
import java.util.Map;

public class CloudApi {
    private final HttpClient client;

    public CloudApi(HttpClient client) {
        this.client = client;
    }

    /** List tenant applications */
    public CloudBackendApplicationsListResponse backendApplicationsList(Integer pageSize, String cursor) throws Exception {
        String query = buildQueryString(List.of(
            new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            new QueryParameterSpec("cursor", cursor, "form", true, false, null)
        ));
        Object raw = client.get(ApiPaths.appendQueryString(ApiPaths.backendPath("/admin/cloud/applications"), query));
        return client.convertValue(raw, new TypeReference<CloudBackendApplicationsListResponse>() {});
    }

    /** Create an IM application */
    public CloudBackendApplicationsCreateResponse201 backendApplicationsCreate(CloudCreateApplicationRequest body) throws Exception {
        Object raw = client.post(ApiPaths.backendPath("/admin/cloud/applications"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudBackendApplicationsCreateResponse201>() {});
    }

    /** Retrieve an IM application */
    public CloudBackendApplicationsRetrieveResponse backendApplicationsRetrieve(String applicationId) throws Exception {
        Object raw = client.get(ApiPaths.backendPath("/admin/cloud/applications/" + serializePathParameter(applicationId, new PathParameterSpec("applicationId", "simple", false)) + ""));
        return client.convertValue(raw, new TypeReference<CloudBackendApplicationsRetrieveResponse>() {});
    }

    /** Update an IM application */
    public CloudBackendApplicationsUpdateResponse backendApplicationsUpdate(String applicationId, CloudUpdateApplicationRequest body) throws Exception {
        Object raw = client.patch(ApiPaths.backendPath("/admin/cloud/applications/" + serializePathParameter(applicationId, new PathParameterSpec("applicationId", "simple", false)) + ""), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudBackendApplicationsUpdateResponse>() {});
    }

    /** List application environments */
    public CloudBackendEnvironmentsListResponse backendEnvironmentsList(String applicationId) throws Exception {
        Object raw = client.get(ApiPaths.backendPath("/admin/cloud/applications/" + serializePathParameter(applicationId, new PathParameterSpec("applicationId", "simple", false)) + "/environments"));
        return client.convertValue(raw, new TypeReference<CloudBackendEnvironmentsListResponse>() {});
    }

    /** List environment credentials (masked) */
    public CloudBackendCredentialsListResponse backendCredentialsList(String applicationId, String environment) throws Exception {
        Object raw = client.get(ApiPaths.backendPath("/admin/cloud/applications/" + serializePathParameter(applicationId, new PathParameterSpec("applicationId", "simple", false)) + "/environments/" + serializePathParameter(environment, new PathParameterSpec("environment", "simple", false)) + "/credentials"));
        return client.convertValue(raw, new TypeReference<CloudBackendCredentialsListResponse>() {});
    }

    /** Create a client credential or server key */
    public CloudBackendCredentialsCreateResponse201 backendCredentialsCreate(String applicationId, String environment, CloudCreateCredentialRequest body) throws Exception {
        Object raw = client.post(ApiPaths.backendPath("/admin/cloud/applications/" + serializePathParameter(applicationId, new PathParameterSpec("applicationId", "simple", false)) + "/environments/" + serializePathParameter(environment, new PathParameterSpec("environment", "simple", false)) + "/credentials"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudBackendCredentialsCreateResponse201>() {});
    }

    /** Revoke an environment credential */
    public CloudBackendCredentialsRevokeResponse backendCredentialsRevoke(String applicationId, String environment, String credentialId) throws Exception {
        Object raw = client.post(ApiPaths.backendPath("/admin/cloud/applications/" + serializePathParameter(applicationId, new PathParameterSpec("applicationId", "simple", false)) + "/environments/" + serializePathParameter(environment, new PathParameterSpec("environment", "simple", false)) + "/credentials/" + serializePathParameter(credentialId, new PathParameterSpec("credentialId", "simple", false)) + "/revoke"), null);
        return client.convertValue(raw, new TypeReference<CloudBackendCredentialsRevokeResponse>() {});
    }

    /** Rotate an environment credential */
    public CloudBackendCredentialsRotateResponse backendCredentialsRotate(String applicationId, String environment, String credentialId) throws Exception {
        Object raw = client.post(ApiPaths.backendPath("/admin/cloud/applications/" + serializePathParameter(applicationId, new PathParameterSpec("applicationId", "simple", false)) + "/environments/" + serializePathParameter(environment, new PathParameterSpec("environment", "simple", false)) + "/credentials/" + serializePathParameter(credentialId, new PathParameterSpec("credentialId", "simple", false)) + "/rotate"), null);
        return client.convertValue(raw, new TypeReference<CloudBackendCredentialsRotateResponse>() {});
    }

    /** List environment application users */
    public CloudBackendUsersListResponse backendUsersList(String applicationId, String environment, Integer pageSize, String cursor, String status) throws Exception {
        String query = buildQueryString(List.of(
            new QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            new QueryParameterSpec("cursor", cursor, "form", true, false, null),
            new QueryParameterSpec("status", status, "form", true, false, null)
        ));
        Object raw = client.get(ApiPaths.appendQueryString(ApiPaths.backendPath("/admin/cloud/applications/" + serializePathParameter(applicationId, new PathParameterSpec("applicationId", "simple", false)) + "/environments/" + serializePathParameter(environment, new PathParameterSpec("environment", "simple", false)) + "/users"), query));
        return client.convertValue(raw, new TypeReference<CloudBackendUsersListResponse>() {});
    }

    /** Create an environment application user */
    public CloudBackendUsersCreateResponse201 backendUsersCreate(String applicationId, String environment, CloudCreateUserRequest body) throws Exception {
        Object raw = client.post(ApiPaths.backendPath("/admin/cloud/applications/" + serializePathParameter(applicationId, new PathParameterSpec("applicationId", "simple", false)) + "/environments/" + serializePathParameter(environment, new PathParameterSpec("environment", "simple", false)) + "/users"), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudBackendUsersCreateResponse201>() {});
    }

    /** Retrieve an environment application user */
    public CloudBackendUsersRetrieveResponse backendUsersRetrieve(String applicationId, String environment, String userId) throws Exception {
        Object raw = client.get(ApiPaths.backendPath("/admin/cloud/applications/" + serializePathParameter(applicationId, new PathParameterSpec("applicationId", "simple", false)) + "/environments/" + serializePathParameter(environment, new PathParameterSpec("environment", "simple", false)) + "/users/" + serializePathParameter(userId, new PathParameterSpec("userId", "simple", false)) + ""));
        return client.convertValue(raw, new TypeReference<CloudBackendUsersRetrieveResponse>() {});
    }

    /** Update an environment application user */
    public CloudBackendUsersUpdateResponse backendUsersUpdate(String applicationId, String environment, String userId, CloudUpdateUserRequest body) throws Exception {
        Object raw = client.patch(ApiPaths.backendPath("/admin/cloud/applications/" + serializePathParameter(applicationId, new PathParameterSpec("applicationId", "simple", false)) + "/environments/" + serializePathParameter(environment, new PathParameterSpec("environment", "simple", false)) + "/users/" + serializePathParameter(userId, new PathParameterSpec("userId", "simple", false)) + ""), body, null, null, "application/json");
        return client.convertValue(raw, new TypeReference<CloudBackendUsersUpdateResponse>() {});
    }

    /** Retrieve environment usage for a calendar month */
    public CloudBackendUsageRetrieveResponse backendUsageRetrieve(String applicationId, String environment, String period) throws Exception {
        String query = buildQueryString(List.of(
            new QueryParameterSpec("period", period, "form", true, false, null)
        ));
        Object raw = client.get(ApiPaths.appendQueryString(ApiPaths.backendPath("/admin/cloud/applications/" + serializePathParameter(applicationId, new PathParameterSpec("applicationId", "simple", false)) + "/environments/" + serializePathParameter(environment, new PathParameterSpec("environment", "simple", false)) + "/usage"), query));
        return client.convertValue(raw, new TypeReference<CloudBackendUsageRetrieveResponse>() {});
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
