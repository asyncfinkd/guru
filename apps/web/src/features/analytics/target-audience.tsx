import {
  type AudienceField,
  type AudienceOffer,
  type AudienceSegment,
  type OfferWording,
  type TargetAudience,
  unwrap,
} from "@guru/api-client";
import { queryOptions, useQuery, useQueryClient } from "@tanstack/react-query";
import { type ReactNode, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Button, Skeleton } from "../../components/ui";
import { api, errorMessage } from "../../lib/api";
import { useSerial } from "../../lib/autosave";
import { jump } from "../starting-point/company-foundation";
import { history, items, preview } from "./audience-view";

export const targetAudienceQuery = (projectId: string) =>
  queryOptions({
    queryKey: ["project", projectId, "target-audience"],
    queryFn: () => unwrap(api.GET("/api/projects/{id}/target-audience", { params: { path: { id: projectId } } })),
  });

/** DOM id of the block, for the Gate 0 «Открыть связанный портрет» link. */
export const AUDIENCE_ANCHOR = "gate1-target-audience";
const PENDING_KEY = "guru:audience-portrait";

/** Remembers which portrait the Gate 1 block should show after navigation. */
export function requestPortrait(projectId: string, portraitId: string) {
  try {
    sessionStorage.setItem(PENDING_KEY, `${projectId}:${portraitId}`);
    localStorage.setItem(`guru:open:${projectId}:analytics:target-audience`, "1");
  } catch {
    // Storage unavailable: Gate 1 opens without selecting the portrait.
  }
}

function takePendingPortrait(projectId: string): string | null {
  try {
    const value = sessionStorage.getItem(PENDING_KEY);
    if (!value?.startsWith(`${projectId}:`)) return null;
    sessionStorage.removeItem(PENDING_KEY);
    return value.slice(projectId.length + 1);
  } catch {
    return null;
  }
}

type RowKind = "need" | "benefit" | "value" | "cta";
type Row = { field: string; kind: RowKind };
const ZONES: { key: "need" | "benefits" | "result"; sign: string; rows: Row[] }[] = [
  {
    key: "need",
    sign: "",
    rows: (["jtbd", "problem", "criteria", "objections"] as const).map((field) => ({ field, kind: "need" })),
  },
  {
    key: "benefits",
    sign: "+",
    rows: (["rational", "irrational", "social"] as const).map((field) => ({ field, kind: "benefit" })),
  },
  {
    key: "result",
    sign: "=",
    rows: [
      { field: "value", kind: "value" },
      ...(["cta_primary", "cta_secondary", "cta_alternative"] as const).map((field) => ({ field, kind: "cta" as const })),
    ],
  },
];

function Icon({ name }: { name: "edit" | "source" | "link" | "copy" | "delete" | "expand" | "history" }) {
  const paths: Record<string, ReactNode> = {
    edit: (
      <>
        <path d="M12 20h9" />
        <path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L9 17l-4 1 1-4Z" />
      </>
    ),
    source: (
      <>
        <path d="M13 5h6v6" />
        <path d="m19 5-9 9" />
        <path d="M19 13v6H5V5h6" />
      </>
    ),
    link: (
      <>
        <path d="M10 13a5 5 0 0 0 7 .5l3-3a5 5 0 0 0-7-7l-1.5 1.5" />
        <path d="M14 11a5 5 0 0 0-7-.5l-3 3a5 5 0 0 0 7 7L12.5 19" />
      </>
    ),
    copy: (
      <>
        <rect x="8" y="8" width="12" height="12" rx="2" />
        <path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2" />
      </>
    ),
    delete: (
      <>
        <path d="M4 7h16" />
        <path d="M10 4h4" />
        <path d="M6 7l1 13h10l1-13" />
        <path d="M10 11v5m4-5v5" />
      </>
    ),
    expand: <path d="m6 9 6 6 6-6" />,
    history: (
      <>
        <path d="M3 12a9 9 0 1 0 2.6-6.4" />
        <path d="M3 4v4h4" />
        <path d="M12 7v5l3 2" />
      </>
    ),
  };
  return (
    <svg
      viewBox="0 0 24 24"
      width="16"
      height="16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      {paths[name]}
    </svg>
  );
}

const iconClass = "inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-canvas hover:text-ink";

/** Gate 1 «Целевая аудитория · Компания» (docs/domain/01-gates-0-2.md «Целевая аудитория · Компания»). */
export function TargetAudienceBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const audience = useQuery(targetAudienceQuery(projectId));
  const serial = useSerial();
  const [activeId, setActiveId] = useState<string | null>(() => takePendingPortrait(projectId));
  const [error, setError] = useState<unknown>(null);
  const panelRef = useRef<HTMLElement>(null);
  const scrolled = useRef(false);

  // Arriving from Gate 0 «Открыть связанный портрет»: bring the portrait into view once.
  useEffect(() => {
    if (!activeId || scrolled.current || !audience.data || !panelRef.current) return;
    scrolled.current = true;
    // Wait for the router scroll reset and the blocks above to settle, as the Gate 0 links do.
    const panel = panelRef.current;
    setTimeout(() => panel.scrollIntoView({ behavior: "smooth", block: "start" }), 600);
  }, [activeId, audience.data]);

  if (audience.isError) return <Alert>{errorMessage(audience.error, t("errors.generic"))}</Alert>;
  if (!audience.data) return <Skeleton className="h-40 w-full" />;
  const data = audience.data;
  const k = "analytics.audience";
  const active = data.segments.find((s) => s.id === activeId) ?? data.segments[0] ?? null;

  /** Every write answers with the whole block; Gate 0 offers and statuses refetch. */
  const run = (task: () => Promise<TargetAudience>) =>
    serial(async () => {
      setError(null);
      try {
        const next = await task();
        queryClient.setQueryData(targetAudienceQuery(projectId).queryKey, next);
        void queryClient.invalidateQueries({
          queryKey: ["project", projectId],
          predicate: (q) => q.queryKey[2] !== "target-audience",
        });
        return next;
      } catch (e) {
        setError(e);
        return null;
      }
    }) as Promise<TargetAudience | null>;
  const path = { params: { path: { id: projectId } } };
  const seg = (id: string) => ({ params: { path: { id: projectId, segment_id: id } } });
  const add = (companySegmentId: string | null) =>
    void run(() =>
      unwrap(
        api.POST("/api/projects/{id}/target-audience/segments", { ...path, body: { company_segment_id: companySegmentId } }),
      ),
    ).then((next) => {
      if (!next) return;
      const created = companySegmentId
        ? next.segments.find((s) => s.company_segment_id === companySegmentId)
        : next.segments[next.segments.length - 1];
      if (created) setActiveId(created.id);
    });
  const linkedSources = new Set(data.segments.map((s) => s.company_segment_id).filter(Boolean));

  return (
    <div className="flex flex-col gap-4 text-sm">
      <p className="text-ink-muted">{t(`${k}.intro`)}</p>
      {error != null && <Alert>{errorMessage(error, t("errors.generic"))}</Alert>}
      <nav className="flex flex-wrap gap-2" aria-label={t(`${k}.tabs`)}>
        {data.segments.map((s, i) => (
          <button
            key={s.id}
            type="button"
            aria-current={s === active ? "page" : "false"}
            className={`rounded-full border px-3 py-1 text-xs ${s === active ? "border-ink bg-ink text-surface" : "border-line hover:bg-canvas"}`}
            onClick={() => setActiveId(s.id)}
          >
            {t(`${k}.tab`, { n: i + 1 })}
          </button>
        ))}
        {data.sources
          .filter((s) => !linkedSources.has(s.id))
          .map((s) => (
            <button
              key={s.id}
              type="button"
              className="rounded-full border border-dashed border-line px-3 py-1 text-xs hover:bg-canvas"
              onClick={() => add(s.id)}
            >
              {s.name ? t(`${k}.sourceTab`, { name: s.name }) : t(`${k}.sourceTabUnnamed`)}
            </button>
          ))}
        <button
          type="button"
          className="rounded-full px-3 py-1 text-xs font-medium text-brand hover:underline"
          onClick={() => add(null)}
        >
          {t(`${k}.add`)}
        </button>
      </nav>
      {active ? (
        <Panel
          key={active.id}
          ref={panelRef}
          data={data}
          segment={active}
          onField={(field, value) =>
            run(() =>
              unwrap(
                api.PATCH("/api/projects/{id}/target-audience/segments/{segment_id}", {
                  ...seg(active.id),
                  body: { field, value },
                }),
              ),
            )
          }
          onLink={(companySegmentId) =>
            run(() =>
              unwrap(
                api.PUT("/api/projects/{id}/target-audience/segments/{segment_id}/link", {
                  ...seg(active.id),
                  body: { company_segment_id: companySegmentId },
                }),
              ),
            )
          }
          onDuplicate={() =>
            void run(() =>
              unwrap(api.POST("/api/projects/{id}/target-audience/segments/{segment_id}/duplicate", seg(active.id))),
            ).then((next) => {
              const i = next?.segments.findIndex((s) => s.id === active.id) ?? -1;
              const copy = i >= 0 ? next?.segments[i + 1] : undefined;
              if (copy) setActiveId(copy.id);
            })
          }
          onDelete={() =>
            void run(() =>
              unwrap(api.POST("/api/projects/{id}/target-audience/segments/{segment_id}/remove", seg(active.id))),
            ).then((next) => next && setActiveId(next.segments[0]?.id ?? null))
          }
          onApprove={(field, value, reason) =>
            unwrap(
              api.POST("/api/projects/{id}/target-audience/segments/{segment_id}/approve", {
                ...seg(active.id),
                body: { field, value, reason },
              }),
            ).then((next) => {
              queryClient.setQueryData(targetAudienceQuery(projectId).queryKey, next);
              void queryClient.invalidateQueries({
                queryKey: ["project", projectId],
                predicate: (q) => q.queryKey[2] !== "target-audience",
              });
            })
          }
        />
      ) : (
        <div className="rounded-lg border border-dashed border-line p-4 text-ink-muted">{t(`${k}.empty`)}</div>
      )}
    </div>
  );
}

type PanelProps = {
  data: TargetAudience;
  segment: AudienceSegment;
  onField: (field: AudienceField, value: string) => Promise<unknown>;
  onLink: (companySegmentId: string | null) => Promise<unknown>;
  onDuplicate: () => void;
  onDelete: () => void;
  onApprove: (field: OfferWording, value: string, reason: string) => Promise<void>;
};

function Panel({
  ref,
  data,
  segment,
  onField,
  onLink,
  onDuplicate,
  onDelete,
  onApprove,
}: PanelProps & { ref: React.Ref<HTMLElement> }) {
  const { t } = useTranslation();
  const k = "analytics.audience";
  const [editingName, setEditingName] = useState(false);
  const [linkOpen, setLinkOpen] = useState(false);
  const selectRef = useRef<HTMLSelectElement>(null);
  const subtitle = [segment.who && segment.who.trim() !== segment.name.trim() ? segment.who : "", segment.geography].filter(
    Boolean,
  );
  const openLink = () => {
    if (!data.sources.length) return jump("segmentation");
    setLinkOpen(true);
    setTimeout(() => selectRef.current?.focus(), 0);
  };

  return (
    <article ref={ref} className="flex flex-col gap-4 rounded-lg border border-line p-4">
      <header className="flex flex-col gap-1">
        {editingName ? (
          <textarea
            autoFocus
            rows={1}
            className="w-full resize-none rounded-lg border border-line bg-surface px-2 py-1 text-base font-semibold"
            placeholder={t(`${k}.namePlaceholder`)}
            defaultValue={segment.name}
            onBlur={(e) => {
              const value = e.target.value;
              setEditingName(false);
              if (value !== segment.name) void onField("name", value);
            }}
          />
        ) : (
          <button
            type="button"
            className={`self-start text-left text-base font-semibold hover:underline ${segment.name ? "" : "text-ink-faint"}`}
            onClick={() => setEditingName(true)}
          >
            {segment.name || t(`${k}.namePlaceholder`)}
          </button>
        )}
        <div className="flex flex-wrap items-center justify-between gap-2">
          <span className="text-xs text-ink-muted">{subtitle.join(" · ")}</span>
          <span className="flex items-center gap-1">
            <button
              type="button"
              className={iconClass}
              aria-expanded={linkOpen}
              aria-label={t(`${k}.link`)}
              title={t(`${k}.link`)}
              onClick={() => (linkOpen ? setLinkOpen(false) : openLink())}
            >
              <Icon name="link" />
            </button>
            {segment.linked && (
              <button
                type="button"
                className={iconClass}
                aria-label={t(`${k}.openSource`)}
                title={t(`${k}.openSource`)}
                onClick={() => jump("segmentation")}
              >
                <Icon name="source" />
              </button>
            )}
            <button
              type="button"
              className={iconClass}
              aria-label={t(`${k}.duplicate`)}
              title={t(`${k}.duplicate`)}
              onClick={onDuplicate}
            >
              <Icon name="copy" />
            </button>
            <button type="button" className={iconClass} aria-label={t(`${k}.delete`)} title={t(`${k}.delete`)} onClick={onDelete}>
              <Icon name="delete" />
            </button>
          </span>
        </div>
        {linkOpen && (
          <div
            className="self-end rounded-lg border border-line bg-surface p-3 shadow-lg"
            onKeyDown={(e) => {
              if (e.key === "Escape") setLinkOpen(false);
            }}
          >
            <label className="flex flex-col gap-1 text-xs text-ink-muted">
              {t(`${k}.linkLabel`)}
              <select
                ref={selectRef}
                className="h-9 rounded-lg border border-line bg-surface px-2 text-sm text-ink"
                value={segment.linked ? (segment.company_segment_id ?? "") : ""}
                onChange={(e) => {
                  const next = e.target.value || null;
                  const taken = data.sources.find((s) => s.id === next)?.portrait_id;
                  if (taken && taken !== segment.id) return;
                  void onLink(next).then(() => setLinkOpen(false));
                }}
              >
                <option value="">{t(`${k}.notLinked`)}</option>
                {data.sources.map((s) => (
                  <option key={s.id} value={s.id} disabled={!!s.portrait_id && s.portrait_id !== segment.id}>
                    {s.name || t(`${k}.unnamedSource`)}
                  </option>
                ))}
              </select>
            </label>
          </div>
        )}
      </header>
      <div className="grid gap-3 lg:grid-cols-3">
        {ZONES.map((zone) => (
          <section key={zone.key} className="flex flex-col gap-1 rounded-lg bg-canvas p-3">
            <header className="mb-1 flex items-center gap-2">
              {zone.sign && <span className="text-lg font-semibold text-ink-muted">{zone.sign}</span>}
              <strong>{t(`${k}.zones.${zone.key}`)}</strong>
            </header>
            {zone.rows.map((row) => (
              <AudienceRow
                key={row.field}
                row={row}
                segment={segment}
                onSave={(value) => onField(row.field as AudienceField, value)}
                onApprove={onApprove}
                onMissing={() => (segment.linked ? jump("offer") : openLink())}
              />
            ))}
          </section>
        ))}
      </div>
    </article>
  );
}

function rawValue(segment: AudienceSegment, row: Row): string {
  const offer = segment.offer;
  if (row.kind === "need") return segment[row.field as "jtbd"];
  if (row.kind === "value") return segment.value;
  return offer ? offer[row.field as keyof AudienceOffer & ("rational" | "cta_primary")] : "";
}

function AudienceRow({
  row,
  segment,
  onSave,
  onApprove,
  onMissing,
}: {
  row: Row;
  segment: AudienceSegment;
  onSave: (value: string) => Promise<unknown>;
  onApprove: (field: OfferWording, value: string, reason: string) => Promise<void>;
  onMissing: () => void;
}) {
  const { t } = useTranslation();
  const k = "analytics.audience";
  const [expanded, setExpanded] = useState(false);
  const [editing, setEditing] = useState(false);
  const [historyOpen, setHistoryOpen] = useState(false);
  const label = t(`${k}.fields.${row.field}`);
  const raw = rawValue(segment, row);
  const offer = segment.offer;
  const wording: OfferWording | null =
    row.kind === "value" && offer ? "unified" : row.kind === "cta" && offer ? (row.field as OfferWording) : null;
  const editable = row.kind === "need" || !!wording || (row.kind === "value" && !offer && segment.value_editable);
  const empty = !raw.trim();
  const missing = row.kind !== "need" && !offer && !editable && empty;
  const list = items(raw, row.field);
  const { text, rest } = preview(list, row.field);
  const display = missing ? t(`${k}.noData`) : text || (editable ? t(`${k}.addValue`) : t(`${k}.noData`));

  let icon: ReactNode = null;
  if (!editing) {
    if (row.kind === "benefit" && offer)
      icon = (
        <button
          type="button"
          className={iconClass}
          title={t(`${k}.benefitSource`)}
          aria-label={t(`${k}.benefitSourceAria`, { label })}
          onClick={() => jump("offer")}
        >
          <Icon name="source" />
        </button>
      );
    else if (wording)
      icon = (
        <button
          type="button"
          className={iconClass}
          title={wording === "unified" ? t(`${k}.refineOffer`) : t(`${k}.refine`, { label })}
          aria-label={wording === "unified" ? t(`${k}.refineOffer`) : t(`${k}.refine`, { label })}
          onClick={() => setEditing(true)}
        >
          <Icon name="edit" />
        </button>
      );
    else if (missing)
      icon = (
        <button
          type="button"
          className={iconClass}
          title={segment.linked ? t(`${k}.noOffer`) : t(`${k}.notLinkedSource`)}
          aria-label={segment.linked ? t(`${k}.noOfferAria`) : t(`${k}.notLinkedAria`)}
          onClick={onMissing}
        >
          <Icon name="link" />
        </button>
      );
    else if (!empty && editable)
      icon = (
        <button
          type="button"
          className={iconClass}
          title={t(`${k}.edit`, { label })}
          aria-label={t(`${k}.editAria`, { label })}
          onClick={() => setEditing(true)}
        >
          <Icon name="edit" />
        </button>
      );
  }

  const mainClass = `flex min-w-0 flex-1 items-center gap-1 text-left ${empty || missing ? "text-ink-faint" : ""}`;
  return (
    <div className="grid grid-cols-[7rem_1fr] gap-2 border-t border-line py-2 first:border-t-0">
      <span className="text-xs text-ink-muted">{label}</span>
      <div className="flex min-w-0 flex-col gap-1">
        {editing && wording ? (
          <ApproveEditor
            wording={wording}
            label={label}
            initial={raw}
            onCancel={() => setEditing(false)}
            onApprove={(value, reason) => onApprove(wording, value, reason).then(() => setEditing(false))}
          />
        ) : editing ? (
          <textarea
            autoFocus
            rows={3}
            className="w-full resize-y rounded-lg border border-line bg-surface px-2 py-1"
            placeholder={t(`${k}.addValue`)}
            defaultValue={raw}
            onBlur={(e) => {
              const value = e.target.value;
              setEditing(false);
              if (value !== raw) void onSave(value);
            }}
          />
        ) : (
          <>
            <div className="flex items-start gap-1">
              {empty && editable ? (
                <button type="button" className={mainClass} onClick={() => setEditing(true)}>
                  {display}
                </button>
              ) : wording ? (
                <button type="button" className={mainClass} aria-expanded={historyOpen} onClick={() => setHistoryOpen((o) => !o)}>
                  {display}
                </button>
              ) : rest.length ? (
                <button type="button" className={mainClass} aria-expanded={expanded} onClick={() => setExpanded((o) => !o)}>
                  <span className="truncate">{display}</span>
                  <small className="shrink-0 text-xs text-ink-muted">{t(`${k}.more`, { count: rest.length })}</small>
                  <Icon name="expand" />
                </button>
              ) : (
                <span className={`${mainClass} whitespace-pre-line`}>{display}</span>
              )}
              {icon}
            </div>
            {wording && offer && historyOpen && (
              <History
                offer={offer}
                wording={wording}
                label={label}
                legacyValue={wording === "unified" ? segment.legacy_value : ""}
              />
            )}
            {expanded && rest.length > 0 && (
              <ul className="list-disc pl-5 text-xs">
                {rest.map((item, i) => (
                  <li key={i}>{item}</li>
                ))}
              </ul>
            )}
          </>
        )}
      </div>
    </div>
  );
}

function ApproveEditor({
  wording,
  label,
  initial,
  onCancel,
  onApprove,
}: {
  wording: OfferWording;
  label: string;
  initial: string;
  onCancel: () => void;
  onApprove: (value: string, reason: string) => Promise<void>;
}) {
  const { t } = useTranslation();
  const k = "analytics.audience";
  const [value, setValue] = useState(initial);
  const [reason, setReason] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const draft = useRef<HTMLTextAreaElement>(null);
  const approve = () => {
    if (!value.trim()) {
      draft.current?.setCustomValidity(
        t(wording === "unified" ? "analytics.audience.emptyOffer" : "analytics.audience.emptyCta"),
      );
      draft.current?.reportValidity();
      return;
    }
    if (value === initial) return onCancel();
    setBusy(true);
    setError("");
    onApprove(value, reason).catch((e: unknown) => {
      setBusy(false);
      setError(errorMessage(e, t("errors.generic")));
    });
  };
  return (
    <div className="flex flex-col gap-2">
      <textarea
        ref={draft}
        autoFocus
        rows={3}
        className="w-full resize-y rounded-lg border border-line bg-surface px-2 py-1"
        aria-label={wording === "unified" ? t(`${k}.offerDraft`) : t(`${k}.ctaDraft`, { label })}
        value={value}
        onChange={(e) => {
          e.target.setCustomValidity("");
          setValue(e.target.value);
        }}
      />
      <input
        type="text"
        className="h-9 rounded-lg border border-line bg-surface px-2"
        aria-label={t(`${k}.reason`)}
        placeholder={t(`${k}.reasonPlaceholder`)}
        value={reason}
        onChange={(e) => setReason(e.target.value)}
      />
      <div className="flex gap-2">
        <Button className="h-8 px-3 text-xs" disabled={busy} onClick={approve}>
          {busy ? t(`${k}.saving`) : t(`${k}.approve`)}
        </Button>
        <Button variant="ghost" className="h-8 px-3 text-xs" onClick={onCancel}>
          {t(`${k}.cancel`)}
        </Button>
      </div>
      {error && (
        <p role="alert" className="text-xs text-danger">
          {error}
        </p>
      )}
    </div>
  );
}

function History({
  offer,
  wording,
  label,
  legacyValue,
}: {
  offer: AudienceOffer;
  wording: OfferWording;
  label: string;
  legacyValue: string;
}) {
  const { t } = useTranslation();
  const k = "analytics.audience.history";
  const entries = history(offer.history, wording);
  if (!entries.length && !legacyValue) return null;
  const isOffer = wording === "unified";
  const empty = isOffer ? t(`${k}.emptyOffer`) : t(`${k}.emptyCta`);
  return (
    <section
      className="flex flex-col gap-2 rounded-lg border border-line bg-surface p-2 text-xs"
      aria-label={isOffer ? t(`${k}.offer`) : t(`${k}.cta`, { label })}
    >
      <ol className="flex flex-col gap-2">
        {entries.map((v, i) => {
          const date = new Date(v.approved_at);
          const need = [
            ["jtbd", v.jtbd],
            ["problem", v.problem],
            ["criteria", v.criteria],
            ["objections", v.objections],
          ].filter(([, x]) => x?.trim());
          const lenses = [
            ["rational", v.rational],
            ["irrational", v.irrational],
            ["social", v.social],
          ].filter(([, x]) => x?.trim());
          return (
            <li key={i} className="flex flex-col gap-0.5 border-t border-line pt-2 first:border-t-0 first:pt-0">
              <div className="flex items-center justify-between gap-2">
                <strong>{v.current ? t(`${k}.current`) : t(`${k}.previous`)}</strong>
                <time className="text-ink-muted">
                  {Number.isNaN(date.valueOf()) ? t(`${k}.noDate`) : date.toLocaleString("ru-RU")}
                </time>
              </div>
              <p className="whitespace-pre-line">{v.value || empty}</p>
              {v.before !== undefined && (
                <small className="text-ink-muted">{t(`${k}.before`, { value: v.before || empty })}</small>
              )}
              <small className="text-ink-muted">
                {v.reason || (v.origin === "gate0" ? t(`${k}.gate0`) : t(`${k}.noReason`))}
              </small>
              {isOffer && need.length > 0 && (
                <Evidence title={t(`${k}.need`)} rows={need.map(([f, x]) => [t(`analytics.audience.fields.${f}`), x!])} />
              )}
              {isOffer && lenses.length > 0 && (
                <Evidence title={t(`${k}.benefits`)} rows={lenses.map(([f, x]) => [t(`analytics.audience.fields.${f}`), x!])} />
              )}
            </li>
          );
        })}
      </ol>
      {legacyValue && (
        <p className="text-ink-muted">
          {t(`${k}.legacy`)}
          <br />
          {legacyValue}
        </p>
      )}
    </section>
  );
}

function Evidence({ title, rows }: { title: string; rows: string[][] }) {
  return (
    <details>
      <summary className="cursor-pointer text-ink-muted">{title}</summary>
      <dl className="mt-1 grid grid-cols-[7rem_1fr] gap-x-2 gap-y-0.5">
        {rows.map(([label, value]) => (
          <div key={label} className="contents">
            <dt className="text-ink-muted">{label}</dt>
            <dd className="whitespace-pre-line">{value}</dd>
          </div>
        ))}
      </dl>
    </details>
  );
}
