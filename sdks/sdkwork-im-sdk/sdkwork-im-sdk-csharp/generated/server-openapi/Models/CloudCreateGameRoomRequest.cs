using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudCreateGameRoomRequest
    {
        public string GameId { get; set; }
        public string Name { get; set; }
        public string OwnerUserId { get; set; }
        public List<string>? MemberUserIds { get; set; }
        public string? MaxMembers { get; set; }
        public Dictionary<string, object>? Metadata { get; set; }
    }
}
