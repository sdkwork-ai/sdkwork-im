using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.BackendApi.Generated.Models
{
    public class CloudEnvironment
    {
        public string Environment { get; set; }
        public string Status { get; set; }
        public Dictionary<string, object> Settings { get; set; }
        public string CreatedAt { get; set; }
        public string UpdatedAt { get; set; }
    }
}
