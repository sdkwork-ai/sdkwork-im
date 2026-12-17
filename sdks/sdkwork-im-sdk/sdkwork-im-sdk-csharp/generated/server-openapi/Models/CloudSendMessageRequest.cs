using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudSendMessageRequest
    {
        public string MessageType { get; set; }
        public Dictionary<string, object>? Payload { get; set; }
        public string? ClientMsgId { get; set; }
        public string? ReplyToMessageId { get; set; }
        public string? SenderUserId { get; set; }
        public string? ConversationId { get; set; }
    }
}
