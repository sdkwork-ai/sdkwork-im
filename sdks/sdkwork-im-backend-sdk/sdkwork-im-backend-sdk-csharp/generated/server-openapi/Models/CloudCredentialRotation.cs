using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.BackendApi.Generated.Models
{
    public class CloudCredentialRotation
    {
        public bool Accepted { get; set; }
        public string? ResourceId { get; set; }
        public string? Status { get; set; }
        public CloudCredential Credential { get; set; }
        public string Secret { get; set; }
    }
}
