using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class DataChannelListData
    {
        public List<DataChannelView> Items { get; set; }
        public DataPageInfo PageInfo { get; set; }
    }
}
