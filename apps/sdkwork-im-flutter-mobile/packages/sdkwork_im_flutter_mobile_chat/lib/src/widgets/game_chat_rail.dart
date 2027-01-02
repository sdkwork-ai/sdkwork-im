import 'package:flutter/material.dart';

/// Localized quick-chat entry displayed by [GameChatRail].
class GameQuickPhrase {
  const GameQuickPhrase({required this.id, required this.label});

  final String id;
  final String label;
}

/// Localized emote entry displayed by [GameChatRail].
class GameEmote {
  const GameEmote({required this.id, required this.label, this.glyph});

  final String id;
  final String label;
  final String? glyph;
}

/// Game quick-chat and emote rail for Flutter chat surfaces.
///
/// The widget only renders and exposes accessibility semantics; message
/// transport is injected through [onQuickPhrase] and [onEmote], which hosts
/// wire to the generated IM SDK room service.
class GameChatRail extends StatelessWidget {
  const GameChatRail({
    super.key,
    required this.quickChatLabel,
    required this.emoteLabel,
    required this.quickPhrases,
    required this.emotes,
    required this.onQuickPhrase,
    required this.onEmote,
    this.disabled = false,
  });

  final String quickChatLabel;
  final String emoteLabel;
  final List<GameQuickPhrase> quickPhrases;
  final List<GameEmote> emotes;
  final ValueChanged<String> onQuickPhrase;
  final ValueChanged<String> onEmote;
  final bool disabled;

  @override
  Widget build(BuildContext context) {
    final colorScheme = Theme.of(context).colorScheme;
    return Semantics(
      container: true,
      label: '$quickChatLabel / $emoteLabel',
      child: Material(
        color: colorScheme.surfaceContainerHighest,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
          child: Wrap(
            spacing: 8,
            runSpacing: 6,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              Semantics(
                container: true,
                label: quickChatLabel,
                child: Wrap(
                  spacing: 6,
                  runSpacing: 4,
                  children: [
                    for (final phrase in quickPhrases)
                      OutlinedButton(
                        key: ValueKey('game-quick-chat-${phrase.id}'),
                        onPressed: disabled ? null : () => onQuickPhrase(phrase.id),
                        child: Semantics(
                          button: true,
                          label: '$quickChatLabel: ${phrase.label}',
                          child: Text(phrase.label),
                        ),
                      ),
                  ],
                ),
              ),
              Semantics(
                container: true,
                label: emoteLabel,
                child: Wrap(
                  spacing: 6,
                  runSpacing: 4,
                  children: [
                    for (final emote in emotes)
                      IconButton(
                        key: ValueKey('game-emote-${emote.id}'),
                        tooltip: emote.label,
                        onPressed: disabled ? null : () => onEmote(emote.id),
                        icon: ExcludeSemantics(
                          child: Text(
                            emote.glyph ?? '😀',
                            style: const TextStyle(fontSize: 18),
                          ),
                        ),
                      ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
