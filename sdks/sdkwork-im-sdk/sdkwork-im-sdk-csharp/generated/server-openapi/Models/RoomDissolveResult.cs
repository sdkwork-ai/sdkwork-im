using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class RoomDissolveResult
    {
        public string RoomId { get; set; }
        public string ConversationId { get; set; }
        public bool Accepted { get; set; }
        public string Status { get; set; }
        public string EventId { get; set; }
        public string ArchivedAt { get; set; }
    }
}
