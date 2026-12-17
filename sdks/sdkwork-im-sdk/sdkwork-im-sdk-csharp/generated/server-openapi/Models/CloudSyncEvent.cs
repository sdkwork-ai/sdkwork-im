using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudSyncEvent
    {
        public string EventSeq { get; set; }
        public string EventType { get; set; }
        public string? ConversationId { get; set; }
        public string? MessageId { get; set; }
        public Dictionary<string, object> Payload { get; set; }
        public string CreatedAt { get; set; }
    }
}
