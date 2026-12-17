using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudCreateGroupConversationRequest
    {
        public string Name { get; set; }
        public List<string> MemberUserIds { get; set; }
        public string? MaxMembers { get; set; }
        public string? AvatarUrl { get; set; }
        public string? OwnerUserId { get; set; }
    }
}
