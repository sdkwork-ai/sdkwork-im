using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.BackendApi.Generated.Models
{
    public class CloudUpdateApplicationRequest
    {
        public string? Name { get; set; }
        public string? Description { get; set; }
        public string? IconUrl { get; set; }
        public string? AppType { get; set; }
        public string? Status { get; set; }
        public Dictionary<string, object>? Settings { get; set; }
    }
}
