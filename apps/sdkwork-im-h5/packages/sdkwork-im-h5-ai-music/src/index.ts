import { createElement } from "react";
import type { FC } from "react";
import { CapabilityUnavailablePage } from "@sdkwork/im-h5-commons";
import { Music } from "lucide-react";
import { useNavigate } from "react-router";
import { useTranslation } from "react-i18next";

/**
 * Fail-closed IM H5 adapter for AI Music.
 *
 * The canonical Music mobile UI lives in sdkwork-music, but its generation page
 * ships a demo fallback when no host handler is injected. IM H5 does not
 * compose the Music App SDK, so this thin adapter renders a typed unavailable
 * page instead of re-exporting the demo-capable page.
 */
export const AIMusicPage: FC = () => {
  const { t } = useTranslation();
  const navigate = useNavigate();

  return createElement(CapabilityUnavailablePage, {
    icon: Music,
    title: t("ai_music.title", "AI Music"),
    message: t(
      "ai_music.unavailable",
      "AI Music is unavailable until its owner SDK is composed.",
    ),
    onBack: () => navigate(-1),
  });
};
