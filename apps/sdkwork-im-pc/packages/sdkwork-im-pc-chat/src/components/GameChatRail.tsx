import React from 'react';

export interface GameQuickPhrase {
  id: string;
  label: string;
}

export interface GameEmote {
  id: string;
  label: string;
  glyph?: string;
}

export interface GameChatRailProps {
  /** Localized label announced for the quick-chat section. */
  quickChatLabel: string;
  /** Localized label announced for the emote section. */
  emoteLabel: string;
  quickPhrases: readonly GameQuickPhrase[];
  emotes: readonly GameEmote[];
  onQuickPhrase: (phraseId: string) => void;
  onEmote: (emoteId: string) => void;
  disabled?: boolean;
  className?: string;
}

/**
 * Game quick-chat and emote rail. The component owns presentation and
 * keyboard/accessibility semantics only; transport is injected by the host
 * through `onQuickPhrase` / `onEmote` (wired to the room service SDK).
 */
export const GameChatRail: React.FC<GameChatRailProps> = ({
  quickChatLabel,
  emoteLabel,
  quickPhrases,
  emotes,
  onQuickPhrase,
  onEmote,
  disabled = false,
  className,
}) => (
  <div
    className={className ?? 'flex flex-wrap items-center gap-2 rounded-lg border border-border-color bg-input-bg p-2'}
    role="toolbar"
    aria-label={`${quickChatLabel} / ${emoteLabel}`}
  >
    <div className="flex flex-wrap items-center gap-1" role="group" aria-label={quickChatLabel}>
      {quickPhrases.map((phrase) => (
        <button
          key={phrase.id}
          type="button"
          disabled={disabled}
          onClick={() => onQuickPhrase(phrase.id)}
          className="rounded-md px-2 py-1 text-xs hover:bg-chat-active-bg disabled:opacity-40"
          aria-label={`${quickChatLabel}: ${phrase.label}`}
        >
          {phrase.label}
        </button>
      ))}
    </div>
    <div className="flex flex-wrap items-center gap-1" role="group" aria-label={emoteLabel}>
      {emotes.map((emote) => (
        <button
          key={emote.id}
          type="button"
          disabled={disabled}
          onClick={() => onEmote(emote.id)}
          className="flex h-7 w-7 items-center justify-center rounded-md text-base hover:bg-chat-active-bg disabled:opacity-40"
          aria-label={`${emoteLabel}: ${emote.label}`}
          title={emote.label}
        >
          <span aria-hidden="true">{emote.glyph ?? '😀'}</span>
        </button>
      ))}
    </div>
  </div>
);
