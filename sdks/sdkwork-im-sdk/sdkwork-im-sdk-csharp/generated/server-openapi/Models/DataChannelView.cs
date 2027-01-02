using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class DataChannelView
    {
        public string ChannelId { get; set; }
        public string TenantId { get; set; }
        public string OrganizationId { get; set; }
        public string? Name { get; set; }
        public string Mode { get; set; }
        public string DeliveryClass { get; set; }
        public List<string> AllowedProtocols { get; set; }
        public int MaxMembers { get; set; }
        public string MaxPayloadBytes { get; set; }
        public string TtlMs { get; set; }
        public int MaxRetainedMessages { get; set; }
        public string CreatedBy { get; set; }
        public string CreatedAtMs { get; set; }
        public string UpdatedAtMs { get; set; }
        public Dictionary<string, string>? Metadata { get; set; }
    }
}
