module github.com/sdkwork/sdkwork-im-sdk-demo/go

go 1.21

require (
	github.com/sdkwork/im-sdk-generated v0.0.0
	github.com/sdkwork/sdk-common-go v0.0.0
)

replace github.com/sdkwork/im-sdk-generated => ../generated/server-openapi

replace github.com/sdkwork/sdk-common-go => ../../../../../sdkwork-sdk-commons/sdkwork-sdk-common-go
