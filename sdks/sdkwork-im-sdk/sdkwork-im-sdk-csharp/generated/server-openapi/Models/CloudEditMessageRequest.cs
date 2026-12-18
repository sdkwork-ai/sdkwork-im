using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudEditMessageRequest
    {
        public string? MessageType { get; set; }
        public Dictionary<string, object>? Payload { get; set; }
    }
}
