using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.BackendApi.Generated.Models
{
    public class CloudCreateCredentialRequest
    {
        public string Kind { get; set; }
        public string? Name { get; set; }
        public List<string>? Scopes { get; set; }
        public string? ExpiresAt { get; set; }
    }
}
