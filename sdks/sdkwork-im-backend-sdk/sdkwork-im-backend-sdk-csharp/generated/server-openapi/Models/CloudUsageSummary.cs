using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.BackendApi.Generated.Models
{
    public class CloudUsageSummary
    {
        public string Period { get; set; }
        public List<CloudUsageMetric> Metrics { get; set; }
    }
}
