export const GAME_QUICK_CHAT_SCHEMA =
  "urn:sdkwork:sdkwork-im:message:custom:game.quick_chat";
export const GAME_EMOTE_SCHEMA =
  "urn:sdkwork:sdkwork-im:message:custom:game.emote";
export const GAME_SYSTEM_NOTICE_SCHEMA =
  "urn:sdkwork:sdkwork-im:message:custom:game.system_notice";

export type GameMessageKind = "quick_chat" | "emote" | "system_notice";

export interface GameMessageDescriptor {
  kind: GameMessageKind;
  phraseId?: string;
  locale?: string;
  emoteId?: string;
  slot?: number;
  noticeId?: string;
  text?: string;
}

function parsePayload(value: unknown): Record<string, unknown> {
  if (value && typeof value === "object" && !Array.isArray(value)) {
    return value as Record<string, unknown>;
  }
  if (typeof value !== "string" || value.trim().length === 0) {
    return {};
  }
  try {
    const parsed: unknown = JSON.parse(value);
    return parsed && typeof parsed === "object" && !Array.isArray(parsed)
      ? (parsed as Record<string, unknown>)
      : {};
  } catch {
    return {};
  }
}

function pickTrimmed(value: unknown): string | undefined {
  return typeof value === "string" && value.trim().length > 0
    ? value.trim()
    : undefined;
}

export function parseGameMessageParts(
  parts: readonly unknown[] | undefined,
): GameMessageDescriptor | undefined {
  if (!Array.isArray(parts)) {
    return undefined;
  }
  for (const rawPart of parts) {
    if (!rawPart || typeof rawPart !== "object" || Array.isArray(rawPart)) {
      continue;
    }
    const part = rawPart as Record<string, unknown>;
    if (part.kind !== "data") {
      continue;
    }
    const schemaRef = typeof part.schemaRef === "string" ? part.schemaRef : "";
    const payload = parsePayload(part.payload);
    if (schemaRef === GAME_QUICK_CHAT_SCHEMA) {
      const phraseId = pickTrimmed(payload.phraseId);
      if (phraseId) {
        const locale = pickTrimmed(payload.locale);
        return { kind: "quick_chat", phraseId, ...(locale ? { locale } : {}) };
      }
    }
    if (schemaRef === GAME_EMOTE_SCHEMA) {
      const emoteId = pickTrimmed(payload.emoteId);
      if (emoteId) {
        const slot = typeof payload.slot === "number" ? payload.slot : undefined;
        return { kind: "emote", emoteId, ...(slot !== undefined ? { slot } : {}) };
      }
    }
    if (schemaRef === GAME_SYSTEM_NOTICE_SCHEMA) {
      const text = pickTrimmed(payload.text);
      if (text) {
        const noticeId = pickTrimmed(payload.noticeId);
        return { kind: "system_notice", text, ...(noticeId ? { noticeId } : {}) };
      }
    }
  }
  return undefined;
}
