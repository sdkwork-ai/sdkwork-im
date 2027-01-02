import type {
  ImDataPublishedEvent,
  ImLiveConnection,
} from "@sdkwork/im-h5-core/sdk/imSdkClient";

const DEFAULT_TIMEOUT_MS = 15_000;

export function waitForConnectionOpen(
  connection: ImLiveConnection,
  timeoutMs = DEFAULT_TIMEOUT_MS,
): Promise<void> {
  return new Promise<void>((resolve, reject) => {
    let settled = false;
    let unsubscribeState: (() => void) | null = null;
    let unsubscribeError: (() => void) | null = null;
    const finish = (error?: Error): void => {
      if (settled) {
        return;
      }
      settled = true;
      clearTimeout(timer);
      unsubscribeState?.();
      unsubscribeError?.();
      if (error) {
        reject(error);
      } else {
        resolve();
      }
    };
    const timer = setTimeout(() => {
      finish(new Error(`Live data stream did not open within ${timeoutMs}ms.`));
    }, timeoutMs);
    unsubscribeError = connection.lifecycle.onError((error: unknown) => {
      finish(error instanceof Error ? error : new Error(String(error)));
    });
    const unsubscribe = connection.lifecycle.onStateChange((state) => {
      if (state.status === "open") {
        finish();
      } else if (state.status === "error" || state.status === "closed") {
        finish(new Error(`Live data stream closed before opening: ${state.reason ?? state.status}`));
      }
    });
    if (settled) {
      unsubscribe();
    } else {
      unsubscribeState = unsubscribe;
    }
  });
}

export function waitForChannelSubscribed(
  connection: ImLiveConnection,
  channelId: string,
  timeoutMs = DEFAULT_TIMEOUT_MS,
): Promise<string[]> {
  return new Promise<string[]>((resolve, reject) => {
    let settled = false;
    let unsubscribe: (() => void) | null = null;
    const finish = (error: Error | null, channels?: string[]): void => {
      if (settled) {
        return;
      }
      settled = true;
      clearTimeout(timer);
      unsubscribe?.();
      if (error) {
        reject(error);
      } else {
        resolve(channels ?? []);
      }
    };
    const timer = setTimeout(() => {
      finish(new Error(`Data subscription acknowledgement timed out after ${timeoutMs}ms.`));
    }, timeoutMs);
    const off = connection.data.onSubscribed((event) => {
      const ids = event.channels.map((channel) => channel.channelId);
      if (ids.includes(channelId)) {
        finish(null, ids);
      }
    });
    if (settled) {
      off();
      return;
    }
    unsubscribe = off;
    connection.data.subscribe([channelId]);
  });
}

export function waitForPublished(
  connection: ImLiveConnection,
  timeoutMs = DEFAULT_TIMEOUT_MS,
): Promise<ImDataPublishedEvent> {
  return new Promise<ImDataPublishedEvent>((resolve, reject) => {
    let settled = false;
    let unsubscribePublished: (() => void) | null = null;
    let unsubscribeError: (() => void) | null = null;
    const finish = (error: Error | null, event?: ImDataPublishedEvent): void => {
      if (settled) {
        return;
      }
      settled = true;
      clearTimeout(timer);
      unsubscribePublished?.();
      unsubscribeError?.();
      if (error) {
        reject(error);
      } else if (event) {
        resolve(event);
      }
    };
    const timer = setTimeout(() => {
      finish(new Error(`Data publish did not complete within ${timeoutMs}ms.`));
    }, timeoutMs);
    unsubscribeError = connection.data.onError((event) => {
      finish(new Error(`Data publish failed: ${event.code} ${event.message}`));
    });
    const offPublished = connection.data.onPublished((event) => finish(null, event));
    if (settled) {
      offPublished();
    } else {
      unsubscribePublished = offPublished;
    }
  });
}
