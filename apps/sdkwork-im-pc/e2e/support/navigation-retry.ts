import { expect as baseExpect, test as base } from '@playwright/test';
import type { Page, Request, Response } from '@playwright/test';

const LOOPBACK_HOSTS = new Set(['localhost', '127.0.0.1', '::1', '[::1]']);
const NAVIGATION_RETRY_ATTEMPTS = 5;
const TRANSIENT_LOOPBACK_ERROR = /net::ERR_NETWORK_CHANGED/iu;
const SUBRESOURCE_SETTLE_MS = 250;

function isLoopbackUrl(url: string): boolean {
  try {
    const parsed = new URL(url, 'http://127.0.0.1');
    return LOOPBACK_HOSTS.has(parsed.hostname);
  } catch {
    return false;
  }
}

function isRetryableLoopbackError(url: string, error: unknown): boolean {
  return isLoopbackUrl(url) && TRANSIENT_LOOPBACK_ERROR.test(String(error));
}

async function retryLoopbackNavigation<T>(
  page: Page,
  url: string,
  navigate: () => Promise<T>,
): Promise<T> {
  let lastError: unknown;
  for (let attempt = 1; attempt <= NAVIGATION_RETRY_ATTEMPTS; attempt += 1) {
    let transientFailure = false;
    const onRequestFailed = (request: Request): void => {
      const errorText = request.failure()?.errorText ?? '';
      if (TRANSIENT_LOOPBACK_ERROR.test(errorText)) {
        transientFailure = true;
      }
    };
    page.on('requestfailed', onRequestFailed);
    try {
      const result = await navigate();
      await new Promise((resolve) => setTimeout(resolve, SUBRESOURCE_SETTLE_MS));
      if (transientFailure) {
        throw new Error('loopback subresource failed with net::ERR_NETWORK_CHANGED');
      }
      return result;
    } catch (error) {
      lastError = error;
      if (attempt >= NAVIGATION_RETRY_ATTEMPTS || !isRetryableLoopbackError(url, error)) {
        throw error;
      }
      await new Promise((resolve) => setTimeout(resolve, attempt * 100));
    } finally {
      page.off('requestfailed', onRequestFailed);
    }
  }
  throw lastError;
}

function installLoopbackNavigationRetry(page: Page): void {
  const originalGoto = page.goto.bind(page);
  const originalReload = page.reload.bind(page);

  page.goto = (url: string, options?: Parameters<Page['goto']>[1]): Promise<Response | null> => (
    retryLoopbackNavigation(page, url, () => originalGoto(url, options))
  );

  page.reload = (options?: Parameters<Page['reload']>[0]): Promise<Response | null> => {
    const currentUrl = page.url();
    return retryLoopbackNavigation(page, currentUrl, () => originalReload(options));
  };
}

export const test = base.extend({
  page: async ({ page }, use) => {
    installLoopbackNavigationRetry(page);
    await use(page);
  },
});

export const expect = baseExpect;
export type { Page } from '@playwright/test';
