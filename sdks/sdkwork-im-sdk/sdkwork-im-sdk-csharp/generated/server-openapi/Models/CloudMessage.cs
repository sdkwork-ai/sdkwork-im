using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudMessage
    {
        public string ConversationId { get; set; }
        public string MessageId { get; set; }
        public string MessageSeq { get; set; }
        public string SenderKind { get; set; }
        public string SenderUserId { get; set; }
        public string? ClientMsgId { get; set; }
        public string MessageType { get; set; }
        public Dictionary<string, object> Payload { get; set; }
        public string? ReplyToMessageId { get; set; }
        public string Status { get; set; }
        public string CreatedAt { get; set; }
        public string UpdatedAt { get; set; }
        public string? EditedAt { get; set; }
        public string? RecalledAt { get; set; }
    }
}
