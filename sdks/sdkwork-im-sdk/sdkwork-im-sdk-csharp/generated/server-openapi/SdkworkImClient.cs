using System;
using SDKwork.Common.Core;
using SdkHttpClient = Sdkwork.Im.Sdk.Generated.Http.HttpClient;
using Sdkwork.Im.Sdk.Generated.Api;

namespace Sdkwork.Im.Sdk.Generated
{
    public class SdkworkImClient
    {
        private readonly SdkHttpClient _httpClient;

        public PresenceApi Presence { get; }
        public RealtimeApi Realtime { get; }
        public CallsApi Calls { get; }
        public SocialApi Social { get; }
        public ChatApi Chat { get; }
        public SpacesApi Spaces { get; }
        public CloudApi Cloud { get; }
        public DataApi Data { get; }

        public SdkworkImClient(string baseUrl)
        {
            _httpClient = new SdkHttpClient(baseUrl);
            Presence = new PresenceApi(_httpClient);
            Realtime = new RealtimeApi(_httpClient);
            Calls = new CallsApi(_httpClient);
            Social = new SocialApi(_httpClient);
            Chat = new ChatApi(_httpClient);
            Spaces = new SpacesApi(_httpClient);
            Cloud = new CloudApi(_httpClient);
            Data = new DataApi(_httpClient);
        }

        public SdkworkImClient(SdkConfig config)
        {
            _httpClient = new SdkHttpClient(config);
            Presence = new PresenceApi(_httpClient);
            Realtime = new RealtimeApi(_httpClient);
            Calls = new CallsApi(_httpClient);
            Social = new SocialApi(_httpClient);
            Chat = new ChatApi(_httpClient);
            Spaces = new SpacesApi(_httpClient);
            Cloud = new CloudApi(_httpClient);
            Data = new DataApi(_httpClient);
        }

        public SdkworkImClient SetApiKey(string apiKey)
        {
            _httpClient.SetApiKey(apiKey);
            return this;
        }

        public SdkworkImClient SetAuthToken(string token)
        {
            _httpClient.SetAuthToken(token);
            return this;
        }

        public SdkworkImClient SetAccessToken(string token)
        {
            _httpClient.SetAccessToken(token);
            return this;
        }

        public SdkworkImClient SetHeader(string key, string value)
        {
            _httpClient.SetHeader(key, value);
            return this;
        }
    }
}
