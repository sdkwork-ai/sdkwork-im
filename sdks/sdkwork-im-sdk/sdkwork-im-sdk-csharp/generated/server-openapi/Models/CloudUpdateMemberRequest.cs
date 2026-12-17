using System;
using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Sdkwork.Im.Sdk.Generated.Models
{
    public class CloudUpdateMemberRequest
    {
        public string? Role { get; set; }
        public string? Nickname { get; set; }
        public string? MutedUntil { get; set; }
    }
}
