package types


type AddDataMemberRequest struct {
	PrincipalId string `json:"principalId"`
	PrincipalKind string `json:"principalKind"`
	Role DataMemberRole `json:"role"`
}
