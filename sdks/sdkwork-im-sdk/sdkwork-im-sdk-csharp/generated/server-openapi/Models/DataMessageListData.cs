using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class DataMessageListData
    {
        public string ChannelId { get; set; }
        public List<DataMessageView> Items { get; set; }
        public DataPageInfo PageInfo { get; set; }
        public string TrimmedThroughSeq { get; set; }
        public string AckedSeq { get; set; }
    }
}
