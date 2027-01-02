using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudGameRoom
    {
        public string RoomId { get; set; }
        public string ConversationId { get; set; }
        public string GameId { get; set; }
        public string Name { get; set; }
        public string? OwnerUserId { get; set; }
        public string Status { get; set; }
        public string MemberCount { get; set; }
        public string MaxMembers { get; set; }
        public Dictionary<string, object> Metadata { get; set; }
        public string CreatedAt { get; set; }
        public string UpdatedAt { get; set; }
        public string? DissolvedAt { get; set; }
    }
}
