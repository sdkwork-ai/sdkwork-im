package api

import (
    "encoding/json"
    "fmt"
    "net/url"
    "strings"
    sdktypes "github.com/sdkwork/im-backend-api-generated/types"
    sdkhttp "github.com/sdkwork/im-backend-api-generated/http"
)

type CloudApi struct {
    client *sdkhttp.Client
}

func NewCloudApi(client *sdkhttp.Client) *CloudApi {
    return &CloudApi{client: client}
}

// List tenant applications
func (a *CloudApi) BackendApplicationsList(pageSize *int, cursor *string) (sdktypes.CloudBackendApplicationsListResponse, error) {
    query := BuildQueryString([]QueryParameterSpec{
        {Name: "page_size", Value: func() interface{} { if pageSize == nil { return nil }; return *pageSize }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "cursor", Value: func() interface{} { if cursor == nil { return nil }; return *cursor }(), Style: "form", Explode: true, AllowReserved: false},
    })
    raw, err := a.client.Get(AppendQueryString(BackendApiPath("/admin/cloud/applications"), query), nil, nil)
    if err != nil {
        var zero sdktypes.CloudBackendApplicationsListResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendApplicationsListResponse](raw)
}

// Create an IM application
func (a *CloudApi) BackendApplicationsCreate(body sdktypes.CloudCreateApplicationRequest) (sdktypes.CloudBackendApplicationsCreateResponse201, error) {
    raw, err := a.client.Post(BackendApiPath("/admin/cloud/applications"), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudBackendApplicationsCreateResponse201
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendApplicationsCreateResponse201](raw)
}

// Retrieve an IM application
func (a *CloudApi) BackendApplicationsRetrieve(applicationId string) (sdktypes.CloudBackendApplicationsRetrieveResponse, error) {
    raw, err := a.client.Get(BackendApiPath(fmt.Sprintf("/admin/cloud/applications/%s", SerializePathParameter(applicationId, PathParameterSpec{Name: "applicationId", Style: "simple", Explode: false}))), nil, nil)
    if err != nil {
        var zero sdktypes.CloudBackendApplicationsRetrieveResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendApplicationsRetrieveResponse](raw)
}

// Update an IM application
func (a *CloudApi) BackendApplicationsUpdate(applicationId string, body sdktypes.CloudUpdateApplicationRequest) (sdktypes.CloudBackendApplicationsUpdateResponse, error) {
    raw, err := a.client.Patch(BackendApiPath(fmt.Sprintf("/admin/cloud/applications/%s", SerializePathParameter(applicationId, PathParameterSpec{Name: "applicationId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudBackendApplicationsUpdateResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendApplicationsUpdateResponse](raw)
}

// List application environments
func (a *CloudApi) BackendEnvironmentsList(applicationId string) (sdktypes.CloudBackendEnvironmentsListResponse, error) {
    raw, err := a.client.Get(BackendApiPath(fmt.Sprintf("/admin/cloud/applications/%s/environments", SerializePathParameter(applicationId, PathParameterSpec{Name: "applicationId", Style: "simple", Explode: false}))), nil, nil)
    if err != nil {
        var zero sdktypes.CloudBackendEnvironmentsListResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendEnvironmentsListResponse](raw)
}

// List environment credentials (masked)
func (a *CloudApi) BackendCredentialsList(applicationId string, environment string) (sdktypes.CloudBackendCredentialsListResponse, error) {
    raw, err := a.client.Get(BackendApiPath(fmt.Sprintf("/admin/cloud/applications/%s/environments/%s/credentials", SerializePathParameter(applicationId, PathParameterSpec{Name: "applicationId", Style: "simple", Explode: false}), SerializePathParameter(environment, PathParameterSpec{Name: "environment", Style: "simple", Explode: false}))), nil, nil)
    if err != nil {
        var zero sdktypes.CloudBackendCredentialsListResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendCredentialsListResponse](raw)
}

// Create a client credential or server key
func (a *CloudApi) BackendCredentialsCreate(applicationId string, environment string, body sdktypes.CloudCreateCredentialRequest) (sdktypes.CloudBackendCredentialsCreateResponse201, error) {
    raw, err := a.client.Post(BackendApiPath(fmt.Sprintf("/admin/cloud/applications/%s/environments/%s/credentials", SerializePathParameter(applicationId, PathParameterSpec{Name: "applicationId", Style: "simple", Explode: false}), SerializePathParameter(environment, PathParameterSpec{Name: "environment", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudBackendCredentialsCreateResponse201
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendCredentialsCreateResponse201](raw)
}

// Revoke an environment credential
func (a *CloudApi) BackendCredentialsRevoke(applicationId string, environment string, credentialId string) (sdktypes.CloudBackendCredentialsRevokeResponse, error) {
    raw, err := a.client.Post(BackendApiPath(fmt.Sprintf("/admin/cloud/applications/%s/environments/%s/credentials/%s/revoke", SerializePathParameter(applicationId, PathParameterSpec{Name: "applicationId", Style: "simple", Explode: false}), SerializePathParameter(environment, PathParameterSpec{Name: "environment", Style: "simple", Explode: false}), SerializePathParameter(credentialId, PathParameterSpec{Name: "credentialId", Style: "simple", Explode: false}))), nil, nil, nil, "")
    if err != nil {
        var zero sdktypes.CloudBackendCredentialsRevokeResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendCredentialsRevokeResponse](raw)
}

// Rotate an environment credential
func (a *CloudApi) BackendCredentialsRotate(applicationId string, environment string, credentialId string) (sdktypes.CloudBackendCredentialsRotateResponse, error) {
    raw, err := a.client.Post(BackendApiPath(fmt.Sprintf("/admin/cloud/applications/%s/environments/%s/credentials/%s/rotate", SerializePathParameter(applicationId, PathParameterSpec{Name: "applicationId", Style: "simple", Explode: false}), SerializePathParameter(environment, PathParameterSpec{Name: "environment", Style: "simple", Explode: false}), SerializePathParameter(credentialId, PathParameterSpec{Name: "credentialId", Style: "simple", Explode: false}))), nil, nil, nil, "")
    if err != nil {
        var zero sdktypes.CloudBackendCredentialsRotateResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendCredentialsRotateResponse](raw)
}

// List environment application users
func (a *CloudApi) BackendUsersList(applicationId string, environment string, pageSize *int, cursor *string, status *string) (sdktypes.CloudBackendUsersListResponse, error) {
    query := BuildQueryString([]QueryParameterSpec{
        {Name: "page_size", Value: func() interface{} { if pageSize == nil { return nil }; return *pageSize }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "cursor", Value: func() interface{} { if cursor == nil { return nil }; return *cursor }(), Style: "form", Explode: true, AllowReserved: false},
        {Name: "status", Value: func() interface{} { if status == nil { return nil }; return *status }(), Style: "form", Explode: true, AllowReserved: false},
    })
    raw, err := a.client.Get(AppendQueryString(BackendApiPath(fmt.Sprintf("/admin/cloud/applications/%s/environments/%s/users", SerializePathParameter(applicationId, PathParameterSpec{Name: "applicationId", Style: "simple", Explode: false}), SerializePathParameter(environment, PathParameterSpec{Name: "environment", Style: "simple", Explode: false}))), query), nil, nil)
    if err != nil {
        var zero sdktypes.CloudBackendUsersListResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendUsersListResponse](raw)
}

// Create an environment application user
func (a *CloudApi) BackendUsersCreate(applicationId string, environment string, body sdktypes.CloudCreateUserRequest) (sdktypes.CloudBackendUsersCreateResponse201, error) {
    raw, err := a.client.Post(BackendApiPath(fmt.Sprintf("/admin/cloud/applications/%s/environments/%s/users", SerializePathParameter(applicationId, PathParameterSpec{Name: "applicationId", Style: "simple", Explode: false}), SerializePathParameter(environment, PathParameterSpec{Name: "environment", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudBackendUsersCreateResponse201
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendUsersCreateResponse201](raw)
}

// Retrieve an environment application user
func (a *CloudApi) BackendUsersRetrieve(applicationId string, environment string, userId string) (sdktypes.CloudBackendUsersRetrieveResponse, error) {
    raw, err := a.client.Get(BackendApiPath(fmt.Sprintf("/admin/cloud/applications/%s/environments/%s/users/%s", SerializePathParameter(applicationId, PathParameterSpec{Name: "applicationId", Style: "simple", Explode: false}), SerializePathParameter(environment, PathParameterSpec{Name: "environment", Style: "simple", Explode: false}), SerializePathParameter(userId, PathParameterSpec{Name: "userId", Style: "simple", Explode: false}))), nil, nil)
    if err != nil {
        var zero sdktypes.CloudBackendUsersRetrieveResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendUsersRetrieveResponse](raw)
}

// Update an environment application user
func (a *CloudApi) BackendUsersUpdate(applicationId string, environment string, userId string, body sdktypes.CloudUpdateUserRequest) (sdktypes.CloudBackendUsersUpdateResponse, error) {
    raw, err := a.client.Patch(BackendApiPath(fmt.Sprintf("/admin/cloud/applications/%s/environments/%s/users/%s", SerializePathParameter(applicationId, PathParameterSpec{Name: "applicationId", Style: "simple", Explode: false}), SerializePathParameter(environment, PathParameterSpec{Name: "environment", Style: "simple", Explode: false}), SerializePathParameter(userId, PathParameterSpec{Name: "userId", Style: "simple", Explode: false}))), body, nil, nil, "application/json")
    if err != nil {
        var zero sdktypes.CloudBackendUsersUpdateResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendUsersUpdateResponse](raw)
}

// Retrieve environment usage for a calendar month
func (a *CloudApi) BackendUsageRetrieve(applicationId string, environment string, period *string) (sdktypes.CloudBackendUsageRetrieveResponse, error) {
    query := BuildQueryString([]QueryParameterSpec{
        {Name: "period", Value: func() interface{} { if period == nil { return nil }; return *period }(), Style: "form", Explode: true, AllowReserved: false},
    })
    raw, err := a.client.Get(AppendQueryString(BackendApiPath(fmt.Sprintf("/admin/cloud/applications/%s/environments/%s/usage", SerializePathParameter(applicationId, PathParameterSpec{Name: "applicationId", Style: "simple", Explode: false}), SerializePathParameter(environment, PathParameterSpec{Name: "environment", Style: "simple", Explode: false}))), query), nil, nil)
    if err != nil {
        var zero sdktypes.CloudBackendUsageRetrieveResponse
        return zero, err
    }
    return decodeResult[sdktypes.CloudBackendUsageRetrieveResponse](raw)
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
