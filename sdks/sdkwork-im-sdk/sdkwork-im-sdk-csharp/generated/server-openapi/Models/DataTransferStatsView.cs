using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class DataTransferStatsView
    {
        public string ChannelCount { get; set; }
        public string ActiveLinkCount { get; set; }
        public string TotalChannelsCreated { get; set; }
        public string TotalChannelsDeleted { get; set; }
        public string TotalMessagesPublished { get; set; }
        public string TotalMessageBytes { get; set; }
        public string TotalDeliveries { get; set; }
        public string TotalRealtimeDropped { get; set; }
        public string TotalBackpressureDropped { get; set; }
        public string TotalRateLimited { get; set; }
        public string TotalDuplicates { get; set; }
        public string TotalTrimmedMessages { get; set; }
        public string PendingMessages { get; set; }
    }
}
