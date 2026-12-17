using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudToken
    {
        public string UserId { get; set; }
        public string SessionId { get; set; }
        public string DeviceId { get; set; }
        public string Token { get; set; }
        public string ExpiresAt { get; set; }
    }
}
