using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.BackendApi.Generated.Models
{
    public class CloudCredential
    {
        public string CredentialId { get; set; }
        public string ApplicationId { get; set; }
        public string Environment { get; set; }
        public string Kind { get; set; }
        public string Name { get; set; }
        public string SecretPrefix { get; set; }
        public List<string> Scopes { get; set; }
        public string Status { get; set; }
        public string CreatedBy { get; set; }
        public string CreatedAt { get; set; }
        public string? LastUsedAt { get; set; }
        public string? ExpiresAt { get; set; }
        public string? RevokedAt { get; set; }
    }
}
