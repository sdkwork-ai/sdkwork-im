using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.BackendApi.Generated.Models
{
    public class CloudCreateUserRequest
    {
        public string UserId { get; set; }
        public string? Nickname { get; set; }
        public string? AvatarUrl { get; set; }
        public string? Gender { get; set; }
        public Dictionary<string, object>? Profile { get; set; }
        public Dictionary<string, object>? CustomFields { get; set; }
        public List<string>? Tags { get; set; }
        public string? PlatformUserId { get; set; }
    }
}
