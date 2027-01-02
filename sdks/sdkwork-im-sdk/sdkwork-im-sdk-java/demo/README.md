# Java Data Transfer Game Demo

Status: active
Owner: `sdkwork-im`
Package: `com.sdkwork:sdkwork-im-sdk`

`DataTransferGameDemo.java` is the complete Java demo for the unified game
data transfer contract. It mirrors the TypeScript/Flutter/Python demo:
`GameDataProfile` resolves the four game scenarios to the generic channel
policy and reserved metadata keys, builds the shared game envelope, and the
demo creates direct/group/broadcast channels, publishes through the generated
`DataApi`, pulls and validates envelopes, ACKs, and cleans up.

## Run

Build the generated Java module (requires the `com.sdkwork:sdk-common:1.0.0`
artifact from the SDKWork Maven repository), then compile the demo against it:

```bash
mvn -f sdks/sdkwork-im-sdk/sdkwork-im-sdk-java/generated/server-openapi/pom.xml package -DskipTests
javac -cp sdks/sdkwork-im-sdk/sdkwork-im-sdk-java/generated/server-openapi/target/classes:<deps> \
  -d /tmp/im-java-demo sdks/sdkwork-im-sdk/sdkwork-im-sdk-java/demo/DataTransferGameDemo.java
IM_BASE_URL=http://127.0.0.1:28080 \
IM_AUTH_TOKEN=... \
IM_ACCESS_TOKEN=... \
IM_DEMO_PEER_ID=2 \
java -cp /tmp/im-java-demo:sdks/sdkwork-im-sdk/sdkwork-im-sdk-java/generated/server-openapi/target/classes:<deps> \
  com.sdkwork.im.sdk.demo.DataTransferGameDemo
```

The generated response `getData()` value is a Jackson-decoded `Map`
(`item.channelId`, `items[]`); the demo normalizes it through `asMap`.
