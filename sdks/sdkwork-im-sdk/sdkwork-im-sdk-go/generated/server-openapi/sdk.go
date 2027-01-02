package im

import (
    "github.com/sdkwork/im-sdk-generated/api"
    sdkhttp "github.com/sdkwork/im-sdk-generated/http"
)

type SdkworkImClient struct {
    http *sdkhttp.Client
    Presence *api.PresenceApi
    Realtime *api.RealtimeApi
    Calls *api.CallsApi
    Social *api.SocialApi
    Chat *api.ChatApi
    Spaces *api.SpacesApi
    Cloud *api.CloudApi
    Data *api.DataApi
}

func NewSdkworkImClient(baseURL string) *SdkworkImClient {
    cfg := sdkhttp.NewDefaultConfig(baseURL)
    return NewSdkworkImClientWithConfig(cfg)
}

func NewSdkworkImClientWithConfig(config sdkhttp.Config) *SdkworkImClient {
    client := sdkhttp.NewClient(config)
    return &SdkworkImClient{
        http: client,
        Presence: api.NewPresenceApi(client),
        Realtime: api.NewRealtimeApi(client),
        Calls: api.NewCallsApi(client),
        Social: api.NewSocialApi(client),
        Chat: api.NewChatApi(client),
        Spaces: api.NewSpacesApi(client),
        Cloud: api.NewCloudApi(client),
        Data: api.NewDataApi(client),
    }
}

func (c *SdkworkImClient) SetApiKey(apiKey string) *SdkworkImClient {
    c.http.SetApiKey(apiKey)
    return c
}

func (c *SdkworkImClient) SetAuthToken(token string) *SdkworkImClient {
    c.http.SetAuthToken(token)
    return c
}

func (c *SdkworkImClient) SetAccessToken(token string) *SdkworkImClient {
    c.http.SetAccessToken(token)
    return c
}

func (c *SdkworkImClient) SetHeader(key string, value string) *SdkworkImClient {
    c.http.SetHeader(key, value)
    return c
}

func (c *SdkworkImClient) Http() *sdkhttp.Client {
    return c.http
}
