using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class DataAckView
    {
        public string ChannelId { get; set; }
        public string AckedSeq { get; set; }
        public string TrimmedThroughSeq { get; set; }
    }
}
