# im-cloud-service

Application-scoped, multi-tenant IM Cloud service. See
`docs/architecture/decisions/ADR-20261217-im-cloud-application-scope.md`.

All public methods receive an explicit `AdminScope`, `AppScope`, or `UserScope`;
the service never infers scope from an ambient value.
