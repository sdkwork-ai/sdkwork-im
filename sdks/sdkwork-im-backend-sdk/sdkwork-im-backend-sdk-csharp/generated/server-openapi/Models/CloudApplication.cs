using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.BackendApi.Generated.Models
{
    public class CloudApplication
    {
        public string ApplicationId { get; set; }
        public string AppKey { get; set; }
        public string Name { get; set; }
        public string Description { get; set; }
        public string? IconUrl { get; set; }
        public string AppType { get; set; }
        public string Status { get; set; }
        public List<CloudEnvironment> Environments { get; set; }
        public string CreatedBy { get; set; }
        public string CreatedAt { get; set; }
        public string UpdatedAt { get; set; }
        public string? DisabledAt { get; set; }
    }
}
