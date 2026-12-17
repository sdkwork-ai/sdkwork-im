using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudConversation
    {
        public string ConversationId { get; set; }
        public string ConversationType { get; set; }
        public string Name { get; set; }
        public string? AvatarUrl { get; set; }
        public string Announcement { get; set; }
        public string? OwnerUserId { get; set; }
        public string MemberCount { get; set; }
        public string MaxMembers { get; set; }
        public string Status { get; set; }
        public string? PeerUserId { get; set; }
        public string? LastMessageId { get; set; }
        public string LastMessageSeq { get; set; }
        public string? LastMessageAt { get; set; }
        public string? LastMessageSummary { get; set; }
        public string UnreadCount { get; set; }
        public bool Pinned { get; set; }
        public bool Muted { get; set; }
        public string CreatedAt { get; set; }
        public string UpdatedAt { get; set; }
    }
}
