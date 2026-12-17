using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudIssueTokenRequest
    {
        public string? DeviceId { get; set; }
        public string? DeviceName { get; set; }
        public string? DeviceType { get; set; }
        public string? OsVersion { get; set; }
        public string? ClientVersion { get; set; }
        public string? ExpiresInSeconds { get; set; }
    }
}
