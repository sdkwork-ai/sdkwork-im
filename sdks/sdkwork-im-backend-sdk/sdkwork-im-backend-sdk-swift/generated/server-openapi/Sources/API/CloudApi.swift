import Foundation

public class CloudApi {
    private let client: HttpClient
    
    public init(client: HttpClient) {
        self.client = client
    }

    /// List tenant applications
    public func backendApplicationsList(pageSize: Int? = nil, cursor: String? = nil) async throws -> CloudBackendApplicationsListResponse? {
        let query = buildQueryString([
            QueryParameterSpec(name: "page_size", value: pageSize, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "cursor", value: cursor, style: "form", explode: true, allowReserved: false, contentType: nil)
        ])
        return try await client.get(ApiPaths.appendQueryString(ApiPaths.backendPath("/admin/cloud/applications"), query), responseType: CloudBackendApplicationsListResponse.self)
    }

    /// Create an IM application
    public func backendApplicationsCreate(body: CloudCreateApplicationRequest) async throws -> CloudBackendApplicationsCreateResponse201? {
        return try await client.post(ApiPaths.backendPath("/admin/cloud/applications"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudBackendApplicationsCreateResponse201.self)
    }

    /// Retrieve an IM application
    public func backendApplicationsRetrieve(applicationId: String) async throws -> CloudBackendApplicationsRetrieveResponse? {
        return try await client.get(ApiPaths.backendPath("/admin/cloud/applications/\(serializePathParameter(applicationId, PathParameterSpec(name: "applicationId", style: "simple", explode: false)))"), responseType: CloudBackendApplicationsRetrieveResponse.self)
    }

    /// Update an IM application
    public func backendApplicationsUpdate(applicationId: String, body: CloudUpdateApplicationRequest) async throws -> CloudBackendApplicationsUpdateResponse? {
        return try await client.patch(ApiPaths.backendPath("/admin/cloud/applications/\(serializePathParameter(applicationId, PathParameterSpec(name: "applicationId", style: "simple", explode: false)))"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudBackendApplicationsUpdateResponse.self)
    }

    /// List application environments
    public func backendEnvironmentsList(applicationId: String) async throws -> CloudBackendEnvironmentsListResponse? {
        return try await client.get(ApiPaths.backendPath("/admin/cloud/applications/\(serializePathParameter(applicationId, PathParameterSpec(name: "applicationId", style: "simple", explode: false)))/environments"), responseType: CloudBackendEnvironmentsListResponse.self)
    }

    /// List environment credentials (masked)
    public func backendCredentialsList(applicationId: String, environment: String) async throws -> CloudBackendCredentialsListResponse? {
        return try await client.get(ApiPaths.backendPath("/admin/cloud/applications/\(serializePathParameter(applicationId, PathParameterSpec(name: "applicationId", style: "simple", explode: false)))/environments/\(serializePathParameter(environment, PathParameterSpec(name: "environment", style: "simple", explode: false)))/credentials"), responseType: CloudBackendCredentialsListResponse.self)
    }

    /// Create a client credential or server key
    public func backendCredentialsCreate(applicationId: String, environment: String, body: CloudCreateCredentialRequest) async throws -> CloudBackendCredentialsCreateResponse201? {
        return try await client.post(ApiPaths.backendPath("/admin/cloud/applications/\(serializePathParameter(applicationId, PathParameterSpec(name: "applicationId", style: "simple", explode: false)))/environments/\(serializePathParameter(environment, PathParameterSpec(name: "environment", style: "simple", explode: false)))/credentials"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudBackendCredentialsCreateResponse201.self)
    }

    /// Revoke an environment credential
    public func backendCredentialsRevoke(applicationId: String, environment: String, credentialId: String) async throws -> CloudBackendCredentialsRevokeResponse? {
        return try await client.post(ApiPaths.backendPath("/admin/cloud/applications/\(serializePathParameter(applicationId, PathParameterSpec(name: "applicationId", style: "simple", explode: false)))/environments/\(serializePathParameter(environment, PathParameterSpec(name: "environment", style: "simple", explode: false)))/credentials/\(serializePathParameter(credentialId, PathParameterSpec(name: "credentialId", style: "simple", explode: false)))/revoke"), body: nil, responseType: CloudBackendCredentialsRevokeResponse.self)
    }

    /// Rotate an environment credential
    public func backendCredentialsRotate(applicationId: String, environment: String, credentialId: String) async throws -> CloudBackendCredentialsRotateResponse? {
        return try await client.post(ApiPaths.backendPath("/admin/cloud/applications/\(serializePathParameter(applicationId, PathParameterSpec(name: "applicationId", style: "simple", explode: false)))/environments/\(serializePathParameter(environment, PathParameterSpec(name: "environment", style: "simple", explode: false)))/credentials/\(serializePathParameter(credentialId, PathParameterSpec(name: "credentialId", style: "simple", explode: false)))/rotate"), body: nil, responseType: CloudBackendCredentialsRotateResponse.self)
    }

    /// List environment application users
    public func backendUsersList(applicationId: String, environment: String, pageSize: Int? = nil, cursor: String? = nil, status: String? = nil) async throws -> CloudBackendUsersListResponse? {
        let query = buildQueryString([
            QueryParameterSpec(name: "page_size", value: pageSize, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "cursor", value: cursor, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "status", value: status, style: "form", explode: true, allowReserved: false, contentType: nil)
        ])
        return try await client.get(ApiPaths.appendQueryString(ApiPaths.backendPath("/admin/cloud/applications/\(serializePathParameter(applicationId, PathParameterSpec(name: "applicationId", style: "simple", explode: false)))/environments/\(serializePathParameter(environment, PathParameterSpec(name: "environment", style: "simple", explode: false)))/users"), query), responseType: CloudBackendUsersListResponse.self)
    }

    /// Create an environment application user
    public func backendUsersCreate(applicationId: String, environment: String, body: CloudCreateUserRequest) async throws -> CloudBackendUsersCreateResponse201? {
        return try await client.post(ApiPaths.backendPath("/admin/cloud/applications/\(serializePathParameter(applicationId, PathParameterSpec(name: "applicationId", style: "simple", explode: false)))/environments/\(serializePathParameter(environment, PathParameterSpec(name: "environment", style: "simple", explode: false)))/users"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudBackendUsersCreateResponse201.self)
    }

    /// Retrieve an environment application user
    public func backendUsersRetrieve(applicationId: String, environment: String, userId: String) async throws -> CloudBackendUsersRetrieveResponse? {
        return try await client.get(ApiPaths.backendPath("/admin/cloud/applications/\(serializePathParameter(applicationId, PathParameterSpec(name: "applicationId", style: "simple", explode: false)))/environments/\(serializePathParameter(environment, PathParameterSpec(name: "environment", style: "simple", explode: false)))/users/\(serializePathParameter(userId, PathParameterSpec(name: "userId", style: "simple", explode: false)))"), responseType: CloudBackendUsersRetrieveResponse.self)
    }

    /// Update an environment application user
    public func backendUsersUpdate(applicationId: String, environment: String, userId: String, body: CloudUpdateUserRequest) async throws -> CloudBackendUsersUpdateResponse? {
        return try await client.patch(ApiPaths.backendPath("/admin/cloud/applications/\(serializePathParameter(applicationId, PathParameterSpec(name: "applicationId", style: "simple", explode: false)))/environments/\(serializePathParameter(environment, PathParameterSpec(name: "environment", style: "simple", explode: false)))/users/\(serializePathParameter(userId, PathParameterSpec(name: "userId", style: "simple", explode: false)))"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudBackendUsersUpdateResponse.self)
    }

    /// Retrieve environment usage for a calendar month
    public func backendUsageRetrieve(applicationId: String, environment: String, period: String? = nil) async throws -> CloudBackendUsageRetrieveResponse? {
        let query = buildQueryString([
            QueryParameterSpec(name: "period", value: period, style: "form", explode: true, allowReserved: false, contentType: nil)
        ])
        return try await client.get(ApiPaths.appendQueryString(ApiPaths.backendPath("/admin/cloud/applications/\(serializePathParameter(applicationId, PathParameterSpec(name: "applicationId", style: "simple", explode: false)))/environments/\(serializePathParameter(environment, PathParameterSpec(name: "environment", style: "simple", explode: false)))/usage"), query), responseType: CloudBackendUsageRetrieveResponse.self)
    }

    private struct PathParameterSpec {
        let name: String
        let style: String
        let explode: Bool
    }

    private func serializePathParameter(_ value: Any?, _ spec: PathParameterSpec) -> String {
        guard let value else { return "" }
        let style = spec.style.isEmpty ? "simple" : spec.style
        if let array = value as? [Any] {
            return serializePathArray(spec.name, array, style, spec.explode)
        }
        if let object = value as? [String: Any] {
            return serializePathObject(spec.name, object, style, spec.explode)
        }
        return pathPrimitivePrefix(spec.name, style) + pathEncode(String(describing: value))
    }

    private func serializePathArray(_ name: String, _ values: [Any], _ style: String, _ explode: Bool) -> String {
        let serialized = values.map { pathEncode(String(describing: $0)) }
        if serialized.isEmpty { return pathPrefix(name, style) }
        if style == "matrix" {
            if explode {
                return serialized.map { ";\(name)=\($0)" }.joined()
            }
            return ";\(name)=" + serialized.joined(separator: ",")
        }
        let separator = explode ? "." : ","
        return pathPrefix(name, style) + serialized.joined(separator: separator)
    }

    private func serializePathObject(_ name: String, _ values: [String: Any], _ style: String, _ explode: Bool) -> String {
        var entries: [String] = []
        var exploded: [String] = []
        for (key, value) in values {
            let escapedKey = pathEncode(key)
            let escapedValue = pathEncode(String(describing: value))
            if explode {
                if style == "matrix" {
                    exploded.append(";\(escapedKey)=\(escapedValue)")
                } else {
                    exploded.append("\(escapedKey)=\(escapedValue)")
                }
            } else {
                entries.append(escapedKey)
                entries.append(escapedValue)
            }
        }
        if style == "matrix" {
            if explode {
                return exploded.joined()
            }
            return ";\(name)=" + entries.joined(separator: ",")
        }
        if explode {
            let separator = style == "label" ? "." : ","
            return pathPrefix(name, style) + exploded.joined(separator: separator)
        }
        return pathPrefix(name, style) + entries.joined(separator: ",")
    }

    private func pathPrefix(_ name: String, _ style: String) -> String {
        if style == "label" { return "." }
        if style == "matrix" { return ";\(name)" }
        return ""
    }

    private func pathPrimitivePrefix(_ name: String, _ style: String) -> String {
        style == "matrix" ? ";\(name)=" : pathPrefix(name, style)
    }

    private func pathEncode(_ value: String) -> String {
        value.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? value
    }

    private struct QueryParameterSpec {
        let name: String
        let value: Any?
        let style: String
        let explode: Bool
        let allowReserved: Bool
        let contentType: String?
    }

    private func buildQueryString(_ parameters: [QueryParameterSpec]) -> String {
        var pairs: [String] = []
        for parameter in parameters {
            appendSerializedParameter(&pairs, parameter)
        }
        return pairs.joined(separator: "&")
    }

    private func appendSerializedParameter(_ pairs: inout [String], _ parameter: QueryParameterSpec) {
        guard let value = parameter.value else { return }
        if let contentType = parameter.contentType, !contentType.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            let data = (try? JSONSerialization.data(withJSONObject: value, options: [])) ?? Data(String(describing: value).utf8)
            let json = String(data: data, encoding: .utf8) ?? String(describing: value)
            pairs.append("\(urlEncode(parameter.name))=\(encodeQueryValue(json, allowReserved: parameter.allowReserved))")
            return
        }

        let style = parameter.style.isEmpty ? "form" : parameter.style
        if style == "deepObject", let object = value as? [String: Any] {
            appendDeepObjectParameter(&pairs, name: parameter.name, values: object, allowReserved: parameter.allowReserved)
        } else if let array = value as? [Any] {
            appendArrayParameter(&pairs, name: parameter.name, values: array, style: style, explode: parameter.explode, allowReserved: parameter.allowReserved)
        } else if let object = value as? [String: Any] {
            appendObjectParameter(&pairs, name: parameter.name, values: object, style: style, explode: parameter.explode, allowReserved: parameter.allowReserved)
        } else {
            pairs.append("\(urlEncode(parameter.name))=\(encodeQueryValue(String(describing: value), allowReserved: parameter.allowReserved))")
        }
    }

    private func appendArrayParameter(
        _ pairs: inout [String],
        name: String,
        values: [Any],
        style: String,
        explode: Bool,
        allowReserved: Bool
    ) {
        let serialized = values.map { String(describing: $0) }
        guard !serialized.isEmpty else { return }
        if style == "form" && explode {
            for item in serialized {
                pairs.append("\(urlEncode(name))=\(encodeQueryValue(item, allowReserved: allowReserved))")
            }
            return
        }
        pairs.append("\(urlEncode(name))=\(encodeQueryValue(serialized.joined(separator: ","), allowReserved: allowReserved))")
    }

    private func appendObjectParameter(
        _ pairs: inout [String],
        name: String,
        values: [String: Any],
        style: String,
        explode: Bool,
        allowReserved: Bool
    ) {
        var serialized: [String] = []
        for (key, value) in values {
            if style == "form" && explode {
                pairs.append("\(urlEncode(key))=\(encodeQueryValue(String(describing: value), allowReserved: allowReserved))")
            } else {
                serialized.append(key)
                serialized.append(String(describing: value))
            }
        }
        if !serialized.isEmpty {
            pairs.append("\(urlEncode(name))=\(encodeQueryValue(serialized.joined(separator: ","), allowReserved: allowReserved))")
        }
    }

    private func appendDeepObjectParameter(_ pairs: inout [String], name: String, values: [String: Any], allowReserved: Bool) {
        for (key, value) in values {
            pairs.append("\(urlEncode("\(name)[\(key)]"))=\(encodeQueryValue(String(describing: value), allowReserved: allowReserved))")
        }
    }

    private func encodeQueryValue(_ value: String, allowReserved: Bool) -> String {
        var encoded = urlEncode(value)
        if !allowReserved { return encoded }
        [
            "%3A": ":", "%2F": "/", "%3F": "?", "%23": "#",
            "%5B": "[", "%5D": "]", "%40": "@", "%21": "!",
            "%24": "$", "%26": "&", "%27": "'", "%28": "(",
            "%29": ")", "%2A": "*", "%2B": "+", "%2C": ",",
            "%3B": ";", "%3D": "=",
        ].forEach { encoded = encoded.replacingOccurrences(of: $0.key, with: $0.value) }
        return encoded
    }

    private func urlEncode(_ value: String) -> String {
        value.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) ?? value
    }

}
