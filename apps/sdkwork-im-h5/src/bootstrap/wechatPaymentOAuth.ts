/**
 * WeChat payment OAuth channel backed by the IAM app SDK.
 *
 * Bootstrap code only: binds the IAM `wechatPaymentOAuth.start` endpoint to
 * the `WechatPaymentOAuthChannel` port consumed by the mobile cashier. UI
 * packages never construct HTTP or SDK clients themselves.
 *
 * The IAM OpenAPI marks the WeChat payment redirect endpoints as external
 * vendor wire, so the generated SDK intentionally omits a typed method for
 * them. The request still goes through the generated SDK's transport (auth
 * headers, retries and response unwrap) instead of raw `fetch`.
 */

import type { SdkworkAppClient as SdkworkIamAppClient } from '@sdkwork/iam-app-sdk';
import { appApiPath } from '@sdkwork/iam-app-sdk';
import type { WechatPaymentOAuthChannel } from '@sdkwork/order-mobile-react-orders';

export function createWechatPaymentOAuthChannel(
  iamAppSdkClient: SdkworkIamAppClient,
): WechatPaymentOAuthChannel {
  return {
    async fetchAuthorizeUrl(redirect: string): Promise<string> {
      const path = appApiPath(
        `/oauth/wechat/payment/start?redirect=${encodeURIComponent(redirect)}`,
      );
      const response = await iamAppSdkClient.http.request<unknown>(path, {
        method: 'GET',
        accessTokenOnly: true,
        sdkworkUnwrapKind: 'data',
      });
      const record = (response ?? {}) as { authorizeUrl?: unknown; authUrl?: unknown };
      const authorizeUrl = record.authorizeUrl ?? record.authUrl;
      if (typeof authorizeUrl !== 'string' || authorizeUrl.trim().length === 0) {
        throw new Error('WeChat payment OAuth start did not return an authorizeUrl.');
      }
      return authorizeUrl;
    },
  };
}
