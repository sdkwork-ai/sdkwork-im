using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudDevice
    {
        public string DeviceId { get; set; }
        public string UserId { get; set; }
        public string DeviceName { get; set; }
        public string DeviceType { get; set; }
        public string OsVersion { get; set; }
        public string ClientVersion { get; set; }
        public string Status { get; set; }
        public string CreatedAt { get; set; }
        public string LastActiveAt { get; set; }
        public string? RevokedAt { get; set; }
    }
}
