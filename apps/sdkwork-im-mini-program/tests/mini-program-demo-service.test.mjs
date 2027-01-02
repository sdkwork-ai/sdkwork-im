import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const here = path.dirname(fileURLToPath(import.meta.url));
const appRoot = path.resolve(here, "..");
const entrySource = path.join(appRoot, "packages", "sdkwork-im-mp-demo", "src", "index.ts");

async function loadDemoModule() {
  const result = await build({
    entryPoints: [entrySource],
    bundle: true,
    format: "esm",
    write: false,
    platform: "node",
    logLevel: "silent",
  });
  const source = result.outputFiles[0].text;
  const encoded = Buffer.from(source, "utf8").toString("base64");
  return import(`data:text/javascript;base64,${encoded}`);
}

function createFakeSdk() {
  const calls = [];
  const frameHandlers = new Set();
  const publishedHandlers = new Set();
  const subscribedHandlers = new Set();
  const errorHandlers = new Set();
  const stateHandlers = new Set();
  let connectionState = { status: "open" };

  const connection = {
    data: {
      subscribe(channelIds) {
        calls.push(["data.subscribe", channelIds]);
        const channels = channelIds.map((channelId) => ({
          channelId,
          mode: "group",
          deliveryClass: "standard",
          allowedProtocols: ["tcp"],
          latestSeq: "0",
          ackedSeq: "0",
          pendingCount: "0",
        }));
        queueMicrotask(() => {
          for (const handler of [...subscribedHandlers]) {
            handler({ channels });
          }
        });
      },
      publish(channelId, payload, options) {
        calls.push(["data.publish", channelId, payload.byteLength, options]);
        queueMicrotask(() => {
          for (const handler of [...publishedHandlers]) {
            handler({
              duplicate: false,
              deliveredLinks: "1",
              droppedLinks: "0",
              payloadOmitted: true,
              message: {
                messageId: "msg-1",
                channelId,
                seq: "1",
                senderPrincipalId: "self",
                senderPrincipalKind: "user",
                deliveryClass: "standard",
                protocol: "tcp",
                priority: 0,
                contentType: "application/octet-stream",
                payload: "",
                payloadBytes: String(payload.byteLength),
                createdAtMs: "1",
                checksum: "1",
              },
            });
          }
        });
        return "cmid-demo-1";
      },
      onFrame(handler) {
        frameHandlers.add(handler);
        return () => frameHandlers.delete(handler);
      },
      onPublished(handler) {
        publishedHandlers.add(handler);
        return () => publishedHandlers.delete(handler);
      },
      onSubscribed(handler) {
        subscribedHandlers.add(handler);
        return () => subscribedHandlers.delete(handler);
      },
      onError(handler) {
        errorHandlers.add(handler);
        return () => errorHandlers.delete(handler);
      },
    },
    lifecycle: {
      onStateChange(handler) {
        stateHandlers.add(handler);
        handler(connectionState);
        return () => stateHandlers.delete(handler);
      },
      onError(handler) {
        errorHandlers.add(handler);
        return () => errorHandlers.delete(handler);
      },
    },
    disconnect() {
      calls.push(["disconnect"]);
      connectionState = { status: "closed" };
    },
  };

  const sdk = {
    connect(options) {
      calls.push(["connect", options]);
      return Promise.resolve(connection);
    },
    data: {
      async createDirectChannel(peer, options) {
        calls.push(["createDirectChannel", peer, options]);
        return { channelId: "dch_direct" };
      },
      async createGroupChannel(name, options) {
        calls.push(["createGroupChannel", name, options]);
        return { channelId: "dch_group" };
      },
      async createBroadcastChannel(name, options) {
        calls.push(["createBroadcastChannel", name, options]);
        return { channelId: "dch_broadcast" };
      },
      async joinBroadcastChannel(channelId, peer) {
        calls.push(["joinBroadcastChannel", channelId, peer]);
        return { channelId, principalId: peer, role: "subscriber" };
      },
      async addMember(channelId, member) {
        calls.push(["addMember", channelId, member]);
        return { channelId, principalId: member.principalId, role: member.role };
      },
      async listMembers(channelId, params) {
        calls.push(["listMembers", channelId, params]);
        return { items: [{ channelId, principalId: "player-2", role: "member" }], pageInfo: { mode: "cursor" } };
      },
      async publishJson(channelId, value, options) {
        calls.push(["publishJson", channelId, value, options]);
        return { duplicate: false, message: { channelId } };
      },
      async listMessages(channelId, params) {
        calls.push(["listMessages", channelId, params]);
        return { items: [{ seq: "7" }], pageInfo: { mode: "cursor" } };
      },
      async ack(channelId, seq) {
        calls.push(["ack", channelId, seq]);
        return { channelId, ackedSeq: String(seq) };
      },
      async stats() {
        calls.push(["stats"]);
        return { channels: 1 };
      },
      async listChannels(params) {
        calls.push(["listChannels", params]);
        return { items: [{ channelId: "dch_group" }], pageInfo: { mode: "cursor" } };
      },
    },
  };

  return {
    sdk,
    calls,
    connection,
    emitFrame(event) {
      for (const handler of [...frameHandlers]) {
        handler(event);
      }
    },
    emitError(event) {
      for (const handler of [...errorHandlers]) {
        handler(event);
      }
    },
  };
}

test("mini-program demo service implements every manifest feature", async () => {
  const mod = await loadDemoModule();
  const manifest = JSON.parse(
    await readFile(
      path.join(appRoot, "packages", "sdkwork-im-mp-demo", "demo.manifest.json"),
      "utf8",
    ),
  );
  const fake = createFakeSdk();
  const service = mod.createImMpDataTransferDemoService(() => fake.sdk);
  const featureIds = manifest.features.map((feature) => feature.id);
  assert.deepEqual(featureIds, mod.imMpDemoFeatures.map((feature) => feature.id));

  for (const featureId of featureIds) {
    const result = await service.runFeature(featureId, { timeoutMs: 500 });
    assert.ok(result !== undefined, `${featureId} must return a result`);
  }

  const broadcast = fake.calls.find((call) => call[0] === "publishJson");
  assert.equal(broadcast?.[1], "dch_broadcast");
  const subscribe = fake.calls.find((call) => call[0] === "data.subscribe");
  assert.deepEqual(subscribe?.[1], ["dch_group"]);
  const publish = fake.calls.find((call) => call[0] === "data.publish");
  assert.equal(publish?.[2], 100 * 1024);

  const frames = [];
  const liveResult = await service.runFeature("live-subscribe-frames", {
    channelId: "dch_group",
    timeoutMs: 500,
    onFrame: (event) => frames.push(event),
  });
  assert.equal(liveResult.subscribed, true);
  fake.emitFrame({
    channelId: "dch_group",
    message: { messageId: "m1", channelId: "dch_group", seq: "1" },
    receivedAt: "now",
  });
  assert.equal(frames.length, 1);

  const chunked = await service.runFeature("chunked-large-publish", {
    channelId: "dch_group",
    timeoutMs: 500,
  });
  assert.equal(chunked.channelId, "dch_group");
  assert.equal(chunked.bytes, 100 * 1024);
  assert.equal(chunked.clientMessageId, "cmid-demo-1");
  assert.equal(chunked.published.message.messageId, "msg-1");
  assert.equal(chunked.published.payloadOmitted, true);

  service.disconnect();
  assert.ok(fake.calls.some((call) => call[0] === "disconnect"));
  await assert.rejects(
    () => service.runFeature("missing-feature"),
    /Unsupported mini-program demo feature/u,
  );
});

test("mini-program demo service surfaces live publish errors and timeout", async () => {
  const mod = await loadDemoModule();
  const fake = createFakeSdk();
  const service = mod.createImMpDataTransferDemoService(() => fake.sdk);
  fake.connection.data.publish = () => {
    queueMicrotask(() => fake.emitError({ code: "data_payload_too_large", message: "too large" }));
    return "cmid-error";
  };
  await assert.rejects(
    () => service.runFeature("chunked-large-publish", { channelId: "dch_group", timeoutMs: 500 }),
    /Chunked data publish failed: data_payload_too_large too large/u,
  );

  const timeoutFake = createFakeSdk();
  timeoutFake.connection.data.subscribe = () => {};
  const timeoutService = mod.createImMpDataTransferDemoService(() => timeoutFake.sdk);
  await assert.rejects(
    () => timeoutService.runFeature("live-subscribe-frames", { channelId: "dch_group", timeoutMs: 20 }),
    /Data subscription acknowledgement timed out/u,
  );
  timeoutService.disconnect();
});
