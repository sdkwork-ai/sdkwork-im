import { expect as baseExpect, test as base } from '@playwright/test';
import type { Page, Response } from '@playwright/test';

const LOOPBACK_HOSTS = new Set(['localhost', '127.0.0.1', '::1', '[::1]']);
const NAVIGATION_RETRY_ATTEMPTS = 3;
const TRANSIENT_LOOPBACK_ERROR = /net::ERR_NETWORK_CHANGED/iu;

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
  url: string,
  navigate: () => Promise<T>,
): Promise<T> {
  let lastError: unknown;
  for (let attempt = 1; attempt <= NAVIGATION_RETRY_ATTEMPTS; attempt += 1) {
    try {
      return await navigate();
    } catch (error) {
      lastError = error;
      if (attempt >= NAVIGATION_RETRY_ATTEMPTS || !isRetryableLoopbackError(url, error)) {
        throw error;
      }
      await new Promise((resolve) => setTimeout(resolve, attempt * 100));
    }
  }
  throw lastError;
}

function installLoopbackNavigationRetry(page: Page): void {
  const originalGoto = page.goto.bind(page);
  const originalReload = page.reload.bind(page);

  page.goto = (url: string, options?: Parameters<Page['goto']>[1]): Promise<Response | null> => (
    retryLoopbackNavigation(url, () => originalGoto(url, options))
  );

  page.reload = (options?: Parameters<Page['reload']>[0]): Promise<Response | null> => {
    const currentUrl = page.url();
    return retryLoopbackNavigation(currentUrl, () => originalReload(options));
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
