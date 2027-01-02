using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CreateDataChannelRequest
    {
        public string? Name { get; set; }
        public string? Mode { get; set; }
        public string? DeliveryClass { get; set; }
        public List<string>? AllowedProtocols { get; set; }
        public string? DirectPeerPrincipalId { get; set; }
        public string? DirectPeerPrincipalKind { get; set; }
        public int? MaxMembers { get; set; }
        public string? MaxPayloadBytes { get; set; }
        public string? TtlMs { get; set; }
        public int? MaxRetainedMessages { get; set; }
        public Dictionary<string, string>? Metadata { get; set; }
    }
}
