import {
  createClient,
  type SdkworkBackendClient,
  type SdkworkBackendConfig,
} from '@sdkwork/im-backend-sdk';
import type { Interceptors } from '@sdkwork/sdk-common';

import { resolveAppSdkBaseUrl } from './appSdkClient';
import {
  createSdkworkChatRequestContextInterceptors,
  getSdkworkChatGlobalTokenManager,
  readAppSdkSessionTokens,
  resolveAppSdkAccessToken,
  resolveAppSdkAuthToken,
  type SdkworkChatSession,
} from './session';

/**
 * IM Cloud developer-console Backend API client.
 *
 * The generated client carries the SDKWork IAM dual-token pair and the shared
 * request-context interceptors. Console pages must obtain the client through
 * this module instead of constructing raw HTTP requests.
 */
export type ImBackendSdkClient = SdkworkBackendClient;
export type ImBackendSdkClientConfig = SdkworkBackendConfig & {
  interceptors?: Interceptors;
};

let imBackendSdkClient: ImBackendSdkClient | null = null;

export function createImBackendSdkClientConfig(
  session?: SdkworkChatSession | null,
): ImBackendSdkClientConfig {
  const currentSession = session ?? readAppSdkSessionTokens();
  return {
    baseUrl: resolveAppSdkBaseUrl(),
    accessToken: resolveAppSdkAccessToken(currentSession),
    authToken: resolveAppSdkAuthToken(currentSession),
    interceptors: createSdkworkChatRequestContextInterceptors(
      () => readAppSdkSessionTokens() ?? currentSession,
    ),
    platform: 'pc',
    tokenManager: getSdkworkChatGlobalTokenManager(),
  };
}

export function initImBackendSdkClient(
  config: ImBackendSdkClientConfig = createImBackendSdkClientConfig(),
): ImBackendSdkClient {
  imBackendSdkClient = createClient(config);
  return imBackendSdkClient;
}

export function getImBackendSdkClient(): ImBackendSdkClient {
  return imBackendSdkClient ?? initImBackendSdkClient();
}

export function getImBackendSdkClientWithSession(
  session = readAppSdkSessionTokens(),
): ImBackendSdkClient {
  return initImBackendSdkClient(createImBackendSdkClientConfig(session));
}

export function resetImBackendSdkClient(): void {
  imBackendSdkClient = null;
}
