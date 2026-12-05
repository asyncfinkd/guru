import { ApiError, type LegalModel, type MarketingSystem, type ToolStatus, unwrap } from "@guru/api-client";
import { useQuery } from "@tanstack/react-query";
import { Fragment, useRef, useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Button } from "../../components/ui";
import { api, errorMessage, marketingQuery } from "../../lib/api";
import { isConflict, orNull, useInvalidateProject, useSerial } from "../../lib/autosave";
import { type PlatformDoc, PlatformSection } from "./platform";
import { SegmentationSkeleton } from "./skeletons";

type Infra = MarketingSystem["infra"][number];
type Channel = MarketingSystem["channels"][number];
type Doc = { platform: PlatformDoc; infra: Infra[]; channels: Channel[] };

const docOf = (m: MarketingSystem): Doc => {
  const { hub_name, fixed, categories, products, pages, legal } = m.platform;
  return { platform: { hub_name, fixed, categories, products, pages, legal }, infra: m.infra, channels: m.channels };
};

const STATUSES = ["works", "needs_improvement", "broken", "missing", "not_needed"] as const;
const isBad = (s: ToolStatus | null | undefined) => s === "broken" || s === "missing";

const cell = "border-b border-line px-2 py-1.5 align-middle";
const input = "w-full min-w-24 rounded-md border border-line bg-surface px-2 py-1 text-sm";

/** Gate 0 «Текущее состояние маркетинговой системы · Компания» (docs/domain/01-gates-0-2.md). */
export function MarketingSystemBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const query = useQuery(marketingQuery(projectId));
  if (query.isError) return <Alert>{errorMessage(query.error, t("errors.generic"))}</Alert>;
  if (!query.data) return <SegmentationSkeleton />;
  return <MarketingForm projectId={projectId} initial={query.data} />;
}

function MarketingForm({ projectId, initial }: { projectId: string; initial: MarketingSystem }) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [doc, setDoc] = useState<Doc>(() => docOf(initial));
  const [legalModel, setLegalModel] = useState<LegalModel>(initial.platform.legal_model);
  const [error, setError] = useState<unknown>(null);
  const version = useRef(initial.version);
  const saved = useRef(JSON.stringify(docOf(initial)));

  const persist = (next: Doc) => {
    setDoc(next);
    const json = JSON.stringify(next);
    if (json === saved.current) return;
    saved.current = json;
    void serial(async () => {
      setError(null);
      try {
        const saved = await unwrap(
          api.PUT("/api/projects/{id}/marketing-system", {
            params: { path: { id: projectId }, header: { "If-Match": String(version.current) } },
            body: {
              platform: { ...next.platform, hub_name: orNull(next.platform.hub_name) },
              infra: next.infra.map((r) => ({
                key: r.key ?? null,
                name: r.key ? null : r.name,
                status: r.status ?? null,
                comment: orNull(r.comment ?? ""),
              })),
              channels: next.channels.map((r) =>
                r.key
                  ? { key: r.key, status: r.status ?? null }
                  : {
                      key: null,
                      channel: orNull(r.channel),
                      platform: orNull(r.platform),
                      kind: orNull(r.kind),
                      materials: orNull(r.materials),
                      status: r.status ?? null,
                    },
              ),
            },
          }),
        );
        version.current = saved.version;
        setLegalModel(saved.platform.legal_model);
      } catch (err) {
        if (isConflict(err) && err instanceof ApiError) {
          const current = (err.body?.error.details as { current?: MarketingSystem } | undefined)?.current;
          if (current) {
            version.current = current.version;
            saved.current = JSON.stringify(docOf(current));
            setDoc(docOf(current));
            setLegalModel(current.platform.legal_model);
          }
        }
        setError(err);
      }
      await invalidate();
    });
  };

  const setInfra = (i: number, patch: Partial<Infra>, save: boolean) => {
    const next = { ...doc, infra: doc.infra.map((r, j) => (j === i ? { ...r, ...patch } : r)) };
    if (save) persist(next);
    else setDoc(next);
  };
  const setChannel = (i: number, patch: Partial<Channel>, save: boolean) => {
    const next = { ...doc, channels: doc.channels.map((r, j) => (j === i ? { ...r, ...patch } : r)) };
    if (save) persist(next);
    else setDoc(next);
  };
  const addTool = () => {
    const name = window.prompt(t("startingPoint.marketing.toolPrompt"))?.trim();
    if (!name) return;
    persist({ ...doc, infra: [...doc.infra, { key: null, name, hint: null, group: null, status: null, comment: null }] });
  };
  const addChannel = () =>
    persist({
      ...doc,
      channels: [...doc.channels, { key: null, channel: "", platform: "", kind: "", materials: "", status: null }],
    });

  const statusSelect = (value: ToolStatus | null | undefined, onChange: (s: ToolStatus | null) => void, label: string) => (
    <select
      aria-label={label}
      value={value ?? ""}
      onChange={(e) => onChange((e.target.value || null) as ToolStatus | null)}
      className="rounded-md border border-line bg-surface px-2 py-1 text-sm"
    >
      <option value="">{t("startingPoint.marketing.statuses.choose")}</option>
      {STATUSES.map((s) => (
        <option key={s} value={s}>
          {t(`startingPoint.marketing.statuses.${s}`)}
        </option>
      ))}
    </select>
  );
  const removeButton = (onClick: () => void) => (
    <Button variant="ghost" className="!h-7 !px-2" aria-label={t("startingPoint.marketing.remove")} onClick={onClick}>
      ×
    </Button>
  );

  let lastGroup: string | null | undefined;
  return (
    <div className="flex flex-col gap-6">
      {!!error && (
        <Alert>{isConflict(error) ? t("startingPoint.marketing.conflict") : errorMessage(error, t("errors.generic"))}</Alert>
      )}

      <PlatformSection
        projectId={projectId}
        value={doc.platform}
        model={legalModel}
        onChange={(platform, save) => (save ? persist({ ...doc, platform }) : setDoc({ ...doc, platform }))}
        onCommit={() => persist(doc)}
      />

      <section className="flex flex-col gap-2">
        <div>
          <strong className="text-sm">{t("startingPoint.marketing.infraTitle")}</strong>
          <p className="mt-1 text-xs text-ink-muted">{t("startingPoint.marketing.infraHint")}</p>
        </div>
        <div className="overflow-x-auto">
          <table className="w-full border-collapse text-left text-sm">
            <thead className="text-xs text-ink-muted">
              <tr>
                <th className={cell}>{t("startingPoint.marketing.tool")}</th>
                <th className={cell}>{t("startingPoint.marketing.minimum")}</th>
                <th className={cell}>{t("startingPoint.marketing.status")}</th>
                <th className={cell}>{t("startingPoint.marketing.comment")}</th>
              </tr>
            </thead>
            <tbody>
              {doc.infra.map((r, i) => {
                const header = r.group && r.group !== lastGroup ? r.group : null;
                if (r.group) lastGroup = r.group;
                return (
                  <Fragment key={r.key ?? `custom-${i}`}>
                    {header && (
                      <tr>
                        <td colSpan={4} className="px-2 pt-3 pb-1 text-xs font-semibold text-ink-muted">
                          {header}
                        </td>
                      </tr>
                    )}
                    <tr className={isBad(r.status) ? "bg-status-problem/10" : ""}>
                      <td className={`${cell} font-medium`}>{r.name}</td>
                      <td className={`${cell} text-xs text-ink-muted`}>{r.hint ?? ""}</td>
                      <td className={cell}>
                        {statusSelect(
                          r.status,
                          (status) => setInfra(i, { status }, true),
                          `${r.name}: ${t("startingPoint.marketing.status")}`,
                        )}
                      </td>
                      <td className={cell}>
                        <div className="flex items-center gap-1">
                          <input
                            aria-label={`${r.name}: ${t("startingPoint.marketing.comment")}`}
                            placeholder="—"
                            value={r.comment ?? ""}
                            onChange={(e) => setInfra(i, { comment: e.target.value }, false)}
                            onBlur={() => persist(doc)}
                            className={input}
                          />
                          {!r.key && removeButton(() => persist({ ...doc, infra: doc.infra.filter((_, j) => j !== i) }))}
                        </div>
                      </td>
                    </tr>
                  </Fragment>
                );
              })}
            </tbody>
          </table>
        </div>
        <div>
          <Button variant="secondary" className="!h-8" onClick={addTool}>
            {t("startingPoint.marketing.addTool")}
          </Button>
        </div>
      </section>

      <section className="flex flex-col gap-2">
        <div>
          <strong className="text-sm">{t("startingPoint.marketing.channelsTitle")}</strong>
          <p className="mt-1 text-xs text-ink-muted">{t("startingPoint.marketing.channelsHint")}</p>
        </div>
        <div className="overflow-x-auto">
          <table className="w-full border-collapse text-left text-sm">
            <thead className="text-xs text-ink-muted">
              <tr>
                <th className={cell}>{t("startingPoint.marketing.channel")}</th>
                <th className={cell}>{t("startingPoint.marketing.platform")}</th>
                <th className={cell}>{t("startingPoint.marketing.kind")}</th>
                <th className={cell}>{t("startingPoint.marketing.materials")}</th>
                <th className={cell}>{t("startingPoint.marketing.status")}</th>
                <th className={cell} />
              </tr>
            </thead>
            <tbody>
              {doc.channels.map((r, i) => {
                const label = `${r.platform} ${r.kind}`.trim() || t("startingPoint.marketing.channel");
                const text = (field: "channel" | "platform" | "kind" | "materials") =>
                  r.key ? (
                    <span className={field === "materials" ? "text-xs text-ink-muted" : ""}>{r[field]}</span>
                  ) : (
                    <input
                      aria-label={t(`startingPoint.marketing.${field}`)}
                      value={r[field]}
                      onChange={(e) => setChannel(i, { [field]: e.target.value }, false)}
                      onBlur={() => persist(doc)}
                      className={input}
                    />
                  );
                return (
                  <tr key={r.key ?? `custom-${i}`} className={isBad(r.status) ? "bg-status-problem/10" : ""}>
                    <td className={`${cell} font-medium`}>{text("channel")}</td>
                    <td className={cell}>{text("platform")}</td>
                    <td className={cell}>{text("kind")}</td>
                    <td className={cell}>{text("materials")}</td>
                    <td className={cell}>
                      {statusSelect(
                        r.status,
                        (status) => setChannel(i, { status }, true),
                        `${label}: ${t("startingPoint.marketing.status")}`,
                      )}
                    </td>
                    <td className={cell}>
                      {!r.key && removeButton(() => persist({ ...doc, channels: doc.channels.filter((_, j) => j !== i) }))}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
        <div>
          <Button variant="secondary" className="!h-8" onClick={addChannel}>
            {t("startingPoint.marketing.addChannel")}
          </Button>
        </div>
      </section>
    </div>
  );
}
