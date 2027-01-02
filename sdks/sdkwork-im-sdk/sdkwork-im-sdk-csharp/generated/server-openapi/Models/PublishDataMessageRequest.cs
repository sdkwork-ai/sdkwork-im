using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class PublishDataMessageRequest
    {
        public string? ClientMessageId { get; set; }
        public string? DeliveryClass { get; set; }
        public string? Protocol { get; set; }
        public int? Priority { get; set; }
        public string? ContentType { get; set; }
        public string Payload { get; set; }
        public string? TtlMs { get; set; }
        public string? ExcludeDeviceId { get; set; }
    }
}
