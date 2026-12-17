using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.BackendApi.Generated.Models
{
    public class CloudUser
    {
        public string UserId { get; set; }
        public string Nickname { get; set; }
        public string? AvatarUrl { get; set; }
        public string Gender { get; set; }
        public Dictionary<string, object> Profile { get; set; }
        public Dictionary<string, object> CustomFields { get; set; }
        public List<string> Tags { get; set; }
        public string Status { get; set; }
        public string? PlatformUserId { get; set; }
        public string CreatedAt { get; set; }
        public string UpdatedAt { get; set; }
        public string? LastActiveAt { get; set; }
        public string? DeactivatedAt { get; set; }
    }
}
