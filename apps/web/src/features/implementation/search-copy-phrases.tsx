import { useState } from "react";
import { useTranslation } from "react-i18next";

import { smallBtn } from "./blog-parts";
import { kt } from "./paid-tools-query";

const k = `${kt}.editor`;

export function CopySearchPhrases({ phrases }: { phrases: readonly string[] }) {
  const { t } = useTranslation();
  const [status, setStatus] = useState<"idle" | "copying" | "copied" | "failed">("idle");

  async function copy() {
    setStatus("copying");
    try {
      const clipboard = navigator.clipboard;
      if (!clipboard?.writeText) {
        setStatus("failed");
        return;
      }
      await clipboard.writeText(phrases.join("\n"));
      setStatus("copied");
    } catch {
      setStatus("failed");
    }
  }

  return (
    <>
      <button
        type="button"
        className={`${smallBtn} self-start`}
        disabled={phrases.length === 0 || status === "copying"}
        onClick={() => void copy()}
      >
        {status === "copied" ? t(`${k}.copied`) : t(`${k}.copyPhrases`, { count: phrases.length })}
      </button>
      {status === "failed" && (
        <p role="status" className="text-xs text-status-problem">
          {t(`${k}.copyPhrasesFailed`)}
        </p>
      )}
    </>
  );
}
