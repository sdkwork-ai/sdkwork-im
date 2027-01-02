using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class DataMessageView
    {
        public string MessageId { get; set; }
        public string ChannelId { get; set; }
        public string Seq { get; set; }
        public string SenderPrincipalId { get; set; }
        public string SenderPrincipalKind { get; set; }
        public string? SenderDeviceId { get; set; }
        public string? ClientMessageId { get; set; }
        public string DeliveryClass { get; set; }
        public string Protocol { get; set; }
        public int Priority { get; set; }
        public string ContentType { get; set; }
        public string Payload { get; set; }
        public string PayloadBytes { get; set; }
        public string CreatedAtMs { get; set; }
        public string? ExpiresAtMs { get; set; }
        public string Checksum { get; set; }
    }
}
