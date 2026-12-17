using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudConversationPreferences
    {
        public string ConversationId { get; set; }
        public bool Pinned { get; set; }
        public bool Muted { get; set; }
        public bool Hidden { get; set; }
    }
}
