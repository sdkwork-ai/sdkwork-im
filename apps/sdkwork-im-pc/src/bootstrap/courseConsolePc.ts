/**
 * Compatibility entrypoint for the sdkwork-course console host bootstrap.
 *
 * The implementation lives in `@sdkwork/im-pc-core`; the app root only
 * re-exports it so the domain facade package is not hoisted here.
 */
export { bootstrapCourseConsolePcForIm as bootstrapImCourseConsolePcIntegration } from '@sdkwork/im-pc-core';
