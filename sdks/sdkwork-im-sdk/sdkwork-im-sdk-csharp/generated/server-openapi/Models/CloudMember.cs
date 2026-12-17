using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudMember
    {
        public string ConversationId { get; set; }
        public string UserId { get; set; }
        public string Role { get; set; }
        public string State { get; set; }
        public string? Nickname { get; set; }
        public string? MutedUntil { get; set; }
        public string? JoinedAt { get; set; }
    }
}
