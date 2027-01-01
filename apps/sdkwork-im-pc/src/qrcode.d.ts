/**
 * Ambient declaration for the `qrcode` module imported by the shared
 * Knowledgebase PC WeChat scan modal. That sibling package compiles its own
 * `src/qrcode.d.ts`; because the IM PC program typechecks the shared component
 * source through the workspace package alias, the same module shape must be
 * visible here.
 */
declare module 'qrcode' {
  export interface QRCodeRenderOptions {
    width?: number;
    margin?: number;
    errorCorrectionLevel?: 'L' | 'M' | 'Q' | 'H';
    color?: { dark?: string; light?: string };
  }

  export function toDataURL(text: string, options?: QRCodeRenderOptions): Promise<string>;

  const QRCode: { toDataURL: typeof toDataURL };
  export default QRCode;
}
