import React from "react";
import { Megaphone, MessageSquare, Smile } from "lucide-react";
import type { Message } from "@sdkwork-im-h5-types";
import type { GameMessageDescriptor } from "../../services/GameMessage";

const GAME_MESSAGE_ICON = {
  quick_chat: MessageSquare,
  emote: Smile,
  system_notice: Megaphone,
} as const;

export function readGameMessageDescriptor(
  msg: Message,
): GameMessageDescriptor | undefined {
  const candidate = msg.metadata?.gameMessage;
  if (!candidate || typeof candidate !== "object") {
    return undefined;
  }
  const record = candidate as Record<string, unknown>;
  if (
    record.kind !== "quick_chat"
    && record.kind !== "emote"
    && record.kind !== "system_notice"
  ) {
    return undefined;
  }
  return candidate as GameMessageDescriptor;
}

/**
 * H5 game message presentation. Text comes from the server-derived summary /
 * host localization table; no transport or credentials live in this component.
 */
export const GameMessage: React.FC<{ msg: Message; descriptor: GameMessageDescriptor }> = ({
  msg,
  descriptor,
}) => {
  const Icon = GAME_MESSAGE_ICON[descriptor.kind];
  return (
    <span
      className="inline-flex items-start gap-1.5 whitespace-pre-wrap break-words"
      data-game-message={descriptor.kind}
      role="note"
      aria-label={msg.content}
    >
      <Icon size={14} className="mt-[3px] shrink-0 opacity-75" aria-hidden="true" />
      <span>{msg.content}</span>
    </span>
  );
};
