import { useEffect, useMemo, useRef, useState } from "react";
import type { ImLiveConnection } from "@sdkwork/im-h5-core/sdk/imSdkClient";
import { getImSdkClient } from "@sdkwork/im-h5-core/sdk/imSdkClient";

import { IM_H5_DEMO_ROUTE_NAMESPACE, imH5DemoFeatures } from "./demoFeatures";
import {
  waitForChannelSubscribed,
  waitForConnectionOpen,
  waitForPublished,
} from "./demoLive";

export { IM_H5_DEMO_ROUTE_NAMESPACE, imH5DemoFeatures };
export type { ImDemoFeature } from "./demoFeatures";

function formatResult(value: unknown): string {
  if (value instanceof Error) {
    return value.message;
  }
  try {
    return JSON.stringify(value, null, 2);
  } catch {
    return String(value);
  }
}

export function DemoPage() {
  const [peer, setPeer] = useState("player-2");
  const [channelId, setChannelId] = useState("");
  const [output, setOutput] = useState("Demo ready.");
  const [busy, setBusy] = useState(false);
  const [live, setLive] = useState<ImLiveConnection | null>(null);
  const liveRef = useRef<ImLiveConnection | null>(null);

  const sdk = useMemo(() => getImSdkClient(), []);
  useEffect(() => () => {
    liveRef.current?.disconnect();
    liveRef.current = null;
  }, []);

  const ensureLiveConnection = async (): Promise<ImLiveConnection> => {
    if (liveRef.current) {
      return liveRef.current;
    }
    const connection = await sdk.connect({ deviceId: "h5-demo-device" });
    liveRef.current = connection;
    setLive(connection);
    return connection;
  };

  const run = async (label: string, action: () => Promise<unknown>) => {
    setBusy(true);
    try {
      const result = await action();
      setOutput(`${label}\n${formatResult(result)}`);
    } catch (error) {
      setOutput(`${label} failed\n${formatResult(error)}`);
    } finally {
      setBusy(false);
    }
  };

  const ensureChannel = async (): Promise<string> => {
    if (channelId.trim().length > 0) {
      return channelId.trim();
    }
    const created = await sdk.data.createGroupChannel("demo-room", {
      deliveryClass: "standard",
      allowedProtocols: ["tcp", "websocket", "udp"],
    });
    setChannelId(created.channelId);
    return created.channelId;
  };

  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-4 p-6 text-sm">
      <header>
        <h1 className="text-xl font-semibold">IM Data Transfer Demo</h1>
        <p className="text-gray-500">Independent demo package for H5; one runnable demo per data transfer capability.</p>
      </header>
      <div className="grid gap-2 md:grid-cols-3">
        <label className="flex flex-col gap-1">
          <span>Peer principal id</span>
          <input className="rounded border px-2 py-1" value={peer} onChange={(event) => setPeer(event.target.value)} />
        </label>
        <label className="flex flex-col gap-1 md:col-span-2">
          <span>Channel id (optional; created on demand)</span>
          <input className="rounded border px-2 py-1" value={channelId} onChange={(event) => setChannelId(event.target.value)} />
        </label>
      </div>
      <section className="grid gap-3 md:grid-cols-2">
        {imH5DemoFeatures.map((feature) => (
          <article key={feature.id} className="rounded border p-3">
            <h2 className="font-semibold">{feature.title}</h2>
            <p className="text-gray-500">{feature.description}</p>
            <p className="mt-1 text-xs text-gray-400">{feature.routeId}</p>
            <div className="mt-2 flex flex-wrap gap-2">
              {feature.id === "channel-direct" && (
                <button className="rounded bg-blue-600 px-3 py-1 text-white" disabled={busy} onClick={() => void run("Direct channel", async () => {
                  const channel = await sdk.data.createDirectChannel(peer, { deliveryClass: "realtime", allowedProtocols: ["udp", "tcp"] });
                  setChannelId(channel.channelId);
                  return channel;
                })}>Run</button>
              )}
              {feature.id === "channel-group" && (
                <button className="rounded bg-blue-600 px-3 py-1 text-white" disabled={busy} onClick={() => void run("Group channel", async () => {
                  const id = await ensureChannel();
                  const member = await sdk.data.addMember(id, { principalId: peer, role: "member" });
                  const members = await sdk.data.listMembers(id, { pageSize: 20 });
                  return { channelId: id, member, members };
                })}>Run</button>
              )}
              {feature.id === "channel-broadcast" && (
                <button className="rounded bg-blue-600 px-3 py-1 text-white" disabled={busy} onClick={() => void run("Broadcast channel", async () => {
                  const channel = await sdk.data.createBroadcastChannel("demo-arena", { deliveryClass: "realtime" });
                  await sdk.data.joinBroadcastChannel(channel.channelId, peer);
                  const published = await sdk.data.publishJson(channel.channelId, { event: "arena.tick", tick: 1 }, { deliveryClass: "realtime", protocol: "websocket" });
                  setChannelId(channel.channelId);
                  return { channel, published };
                })}>Run</button>
              )}
              {feature.id === "publish-bytes-json" && (
                <button className="rounded bg-blue-600 px-3 py-1 text-white" disabled={busy} onClick={() => void run("Publish JSON", async () => {
                  const id = await ensureChannel();
                  return sdk.data.publishJson(id, { x: 10, y: 20, tick: Date.now() }, { clientMessageId: `demo-${Date.now()}`, deliveryClass: "standard", protocol: "tcp" });
                })}>Run</button>
              )}
              {feature.id === "pull-ack-recovery" && (
                <button className="rounded bg-blue-600 px-3 py-1 text-white" disabled={busy} onClick={() => void run("Pull and ACK", async () => {
                  const id = await ensureChannel();
                  const page = await sdk.data.listMessages(id, { pageSize: 20 });
                  const lastSeq = page.items.at(-1)?.seq ?? "0";
                  const ack = await sdk.data.ack(id, lastSeq);
                  return { page, ack };
                })}>Run</button>
              )}
              {feature.id === "live-subscribe-frames" && (
                <button className="rounded bg-blue-600 px-3 py-1 text-white" disabled={busy} onClick={() => void run("Live subscribe", async () => {
                  const id = await ensureChannel();
                  const connection = await ensureLiveConnection();
                  await waitForConnectionOpen(connection);
                  connection.data.onFrame(({ message }) => setOutput(`data.frame\n${formatResult(message)}`));
                  const subscribedChannels = await waitForChannelSubscribed(connection, id);
                  return { subscribed: id, subscribedChannels };
                })}>Run</button>
              )}
              {feature.id === "chunked-large-publish" && (
                <button className="rounded bg-blue-600 px-3 py-1 text-white" disabled={busy} onClick={() => void run("Chunked publish", async () => {
                  const id = await ensureChannel();
                  const connection = await ensureLiveConnection();
                  await waitForConnectionOpen(connection);
                  const published = waitForPublished(connection);
                  const clientMessageId = connection.data.publish(id, new Uint8Array(100 * 1024), { deliveryClass: "standard", protocol: "tcp" });
                  return { channelId: id, bytes: 102400, clientMessageId, published: await published };
                })}>Run</button>
              )}
              {feature.id === "stats-pagination" && (
                <button className="rounded bg-blue-600 px-3 py-1 text-white" disabled={busy} onClick={() => void run("Stats", async () => {
                  const stats = await sdk.data.stats();
                  const channels = await sdk.data.listChannels({ pageSize: 20 });
                  return { stats, channels };
                })}>Run</button>
              )}
            </div>
          </article>
        ))}
      </section>
      {live && (
        <button className="w-fit rounded border px-3 py-1" onClick={() => {
          liveRef.current?.disconnect();
          liveRef.current = null;
          setLive(null);
        }}>Disconnect live stream</button>
      )}
      <pre className="max-h-80 overflow-auto rounded bg-gray-950 p-3 text-xs text-gray-100">{output}</pre>
    </div>
  );
}

export default DemoPage;
