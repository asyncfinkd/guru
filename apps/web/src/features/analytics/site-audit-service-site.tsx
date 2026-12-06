import { type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";

import { k } from "./site-audit-parts";
import { SiteButton, SiteMark, SitePlaceholder, SitePreview, SiteText } from "./site-audit-site";
import { phoneMask, siteButtons, siteItems, type SiteItem } from "./site-audit-view";

const sk = `${k}.service`;
const s = `${sk}.site`;

/** The section of «Страница услуги» as the visitor sees it (docs «Страница услуги · site-like page»), drawn from the
 * page texts; an empty text shows its label. */
export function ServicePreview({ section, fields }: { section: string; fields: Record<string, string> }) {
  const { t } = useTranslation();
  const [phone, setPhone] = useState("");
  const v = (key: string) => (fields[key] ?? "").trim();
  const label = (key: string) => t(`${sk}.fields.${key}.label`);
  const hint = (key: string) => t(`${sk}.fields.${key}.hint`);
  const mark = (key: string, node: ReactNode) => <SiteMark flag={fields[`${key}__flag`] ?? ""}>{node}</SiteMark>;
  const text = (key: string, className: string) =>
    mark(key, <SiteText value={v(key)} empty={label(key)} className={className} />);
  const h2 = (key: string) => text(key, "text-lg font-semibold");
  const buttons = (key: string, variant: "primary" | "inverse" = "primary") => {
    const list = siteButtons(v(key));
    return mark(
      key,
      <div className="flex flex-wrap gap-2">
        {list.length ? (
          list.map((b, i) => (
            <SiteButton key={i} text={b} variant={i === 0 || variant === "inverse" ? variant : "secondary"} />
          ))
        ) : (
          <SiteButton text="" empty={label(key)} />
        )}
      </div>,
    );
  };
  /** A list text as cards, or a dashed stand-in while it is empty. */
  const cards = (key: string, grid: string, card: (item: SiteItem, i: number) => ReactNode) => {
    const items = siteItems(v(key));
    return mark(
      key,
      items.length ? (
        <div className={`grid gap-2 ${grid}`}>{items.map(card)}</div>
      ) : (
        <SitePlaceholder title={label(key)} hint={hint(key)} />
      ),
    );
  };
  const box = "flex min-w-0 flex-col gap-1 break-words rounded-lg border border-line bg-surface p-3";
  const lines = (body: string[], tick = false) =>
    body.length > 0 && (
      <ul className="flex flex-col gap-0.5 text-ink-muted">
        {body.map((line, i) => (
          <li key={i}>
            {tick && (
              <span aria-hidden="true" className="mr-1 text-brand">
                ✓
              </span>
            )}
            {line}
          </li>
        ))}
      </ul>
    );

  let body: ReactNode;
  switch (section) {
    case "service_hero":
      body = (
        <div className="flex flex-col items-center gap-3 rounded-lg bg-brand-soft px-4 py-8 text-center @xl:px-10">
          {mark(
            "service_social_proof",
            <span className="rounded-full border border-line bg-surface px-3 py-0.5 text-xs">
              {v("service_social_proof") || <i className="text-ink-faint">{label("service_social_proof")}</i>}
            </span>,
          )}
          {text("h1", "text-2xl font-semibold leading-tight @xl:text-3xl")}
          {text("service_subhead", "max-w-xl text-ink-muted")}
          {buttons("service_hero_button")}
          {mark(
            "service_mini_block",
            <ul className="flex flex-wrap justify-center gap-x-4 gap-y-1 text-xs text-ink-muted">
              {(siteButtons(v("service_mini_block")).length
                ? siteButtons(v("service_mini_block"))
                : [label("service_mini_block")]
              ).map((item, i) => (
                <li key={i} className={v("service_mini_block") ? "" : "italic text-ink-faint"}>
                  <span aria-hidden="true" className="mr-1 text-brand">
                    ✓
                  </span>
                  {item}
                </li>
              ))}
            </ul>,
          )}
        </div>
      );
      break;
    case "service_pain_solution":
      body = (
        <>
          {h2("service_pain_title")}
          {cards("service_pain_solutions", "@xl:grid-cols-3", (item, i) => (
            <div key={i} className={box}>
              <span className="text-xs font-medium uppercase tracking-wide text-ink-faint">{t(`${s}.pain`)}</span>
              <b>{item.title}</b>
              {item.body.length > 0 && (
                <>
                  <span className="mt-1 text-xs font-medium uppercase tracking-wide text-brand">
                    {t(`${s}.solution`)}
                  </span>
                  {lines(item.body)}
                </>
              )}
            </div>
          ))}
          {buttons("service_pain_button")}
        </>
      );
      break;
    case "service_cases":
      body = (
        <>
          {mark(
            "service_cases_format",
            <span className="self-start rounded-full border border-line px-2 py-0.5 text-xs text-ink-muted">
              {t(`${s}.format`, { value: v("service_cases_format") || "—" })}
            </span>,
          )}
          {cards("service_cases", "@md:grid-cols-2", (item, i) => (
            <div key={i} className={box}>
              <span className="text-xs text-ink-faint">{t(`${s}.case`, { n: i + 1 })}</span>
              <b>{item.title}</b>
              {lines(item.body)}
            </div>
          ))}
          {cards("service_reviews", "@md:grid-cols-2", (item, i) => (
            <figure key={i} className={`${box} flex-row items-start gap-3`}>
              <span aria-hidden="true" className="size-9 shrink-0 rounded-full bg-brand-soft" />
              <span className="flex flex-col gap-1">
                <blockquote className="italic">«{item.title}»</blockquote>
                {item.body.length > 0 && (
                  <figcaption className="text-xs text-ink-muted">{item.body.join(" · ")}</figcaption>
                )}
              </span>
            </figure>
          ))}
        </>
      );
      break;
    case "service_process":
      body = (
        <>
          {h2("service_process_title")}
          {mark(
            "service_process_steps",
            siteItems(v("service_process_steps")).length ? (
              <ol className="flex flex-col gap-3 border-l-2 border-brand-soft pl-4 @2xl:flex-row @2xl:border-l-0 @2xl:pl-0">
                {siteItems(v("service_process_steps")).map((item, i) => (
                  <li key={i} className="flex flex-1 flex-col gap-1">
                    <span className="flex size-7 items-center justify-center rounded-full bg-brand text-xs font-semibold text-on-brand">
                      {i + 1}
                    </span>
                    <b>{item.title}</b>
                    {lines(item.body)}
                  </li>
                ))}
              </ol>
            ) : (
              <SitePlaceholder title={label("service_process_steps")} hint={hint("service_process_steps")} />
            ),
          )}
          {mark(
            "service_video",
            <SitePlaceholder
              title={`▶ ${label("service_video")}`}
              hint={v("service_video") || hint("service_video")}
            />,
          )}
          {buttons("service_process_buttons")}
        </>
      );
      break;
    case "service_packages":
      body = (
        <>
          <div className="flex flex-col items-center gap-1 text-center">
            {h2("service_packages_title")}
            {text("service_packages_subtitle", "text-ink-muted")}
            {text("service_packages", "max-w-2xl text-sm")}
          </div>
          {cards("service_package_cards", "@xl:grid-cols-3", (item, i) => (
            <div key={i} className={`${box} gap-2`}>
              <b className="text-base">{item.title}</b>
              {lines(item.body, true)}
            </div>
          ))}
        </>
      );
      break;
    case "service_price":
      body = (
        <>
          {h2("service_price_title")}
          {cards("service_price", "@md:grid-cols-2", (item, i) => (
            <div key={i} className={`${box} gap-2 ${i === 0 ? "border-brand" : ""}`}>
              <b className="text-xl">{item.title}</b>
              {lines(item.body, true)}
            </div>
          ))}
          {v("service_bonus")
            ? mark(
                "service_bonus",
                <p className="self-start rounded-lg bg-brand-soft px-3 py-1.5 text-sm font-medium text-brand">
                  {v("service_bonus")}
                </p>,
              )
            : text("service_bonus", "text-sm")}
          {mark(
            "service_payment",
            <div className="text-sm">
              {siteItems(v("service_payment")).length ? (
                lines(
                  siteItems(v("service_payment")).flatMap((item) => [item.title, ...item.body]),
                  true,
                )
              ) : (
                <SiteText value="" empty={label("service_payment")} />
              )}
            </div>,
          )}
          {mark(
            "service_calculator",
            <SitePlaceholder
              title={label("service_calculator")}
              hint={v("service_calculator") || hint("service_calculator")}
            />,
          )}
          {buttons("service_price_buttons")}
        </>
      );
      break;
    case "service_faq":
      body = (
        <>
          {cards("service_faq", "", (item, i) => (
            <details key={i} className="rounded-lg border border-line bg-surface">
              <summary className="cursor-pointer px-3 py-2 font-medium">{item.title}</summary>
              <div className="border-t border-line px-3 py-2 text-ink-muted">
                {item.body.length ? item.body.join(" ") : "—"}
              </div>
            </details>
          ))}
          {buttons("service_faq_button")}
        </>
      );
      break;
    case "service_contacts":
      body = (
        <div className="grid gap-4 @xl:grid-cols-2">
          {mark(
            "service_contact_form",
            <form className={`${box} gap-2`} onSubmit={(e) => e.preventDefault()}>
              <SiteText
                value={v("service_contact_form")}
                empty={label("service_contact_form")}
                className="text-ink-muted"
              />
              <label className="flex flex-col">
                <span className="sr-only">{t(`${s}.name`)}</span>
                <input
                  type="text"
                  autoComplete="off"
                  className="rounded-lg border border-line px-2 py-1.5"
                  placeholder={t(`${s}.name`)}
                />
              </label>
              <label className="flex flex-col">
                <span className="sr-only">{t(`${s}.phone`)}</span>
                <input
                  type="tel"
                  inputMode="tel"
                  autoComplete="off"
                  maxLength={18}
                  className="rounded-lg border border-line px-2 py-1.5"
                  placeholder={t(`${s}.phonePlaceholder`)}
                  value={phone}
                  onChange={(e) => setPhone(phoneMask(e.target.value))}
                />
              </label>
              <label className="flex flex-col">
                <span className="sr-only">{t(`${s}.message`)}</span>
                <textarea
                  rows={2}
                  className="rounded-lg border border-line px-2 py-1.5"
                  placeholder={t(`${s}.message`)}
                />
              </label>
              <SiteButton text={t(`${s}.send`)} />
            </form>,
          )}
          <dl className="flex flex-col gap-3">
            {(
              [
                ["service_contact_phone", "text-lg font-semibold"],
                ["service_contact_messengers", ""],
                ["service_contact_hours", "text-ink-muted"],
              ] as const
            ).map(([key, cls]) => (
              <div key={key} className="flex flex-col">
                <dt className="text-xs uppercase tracking-wide text-ink-faint">{label(key)}</dt>
                <dd>
                  {key === "service_contact_phone" && v(key)
                    ? mark(
                        key,
                        <a
                          href={`tel:${v(key).replace(/[^\d+]/g, "")}`}
                          className={`${cls} text-brand hover:underline`}
                        >
                          {v(key)}
                        </a>,
                      )
                    : key === "service_contact_messengers" && v(key)
                      ? mark(
                          key,
                          <span className="flex flex-wrap gap-2">
                            {siteButtons(v(key)).map((m, i) => (
                              <span key={i} className="rounded-full border border-line bg-surface px-3 py-0.5 text-xs">
                                {m}
                              </span>
                            ))}
                          </span>,
                        )
                      : text(key, cls)}
                </dd>
              </div>
            ))}
          </dl>
        </div>
      );
      break;
    case "service_cross":
      body = (
        <>
          <div className="flex flex-col items-center gap-2 rounded-lg bg-brand px-4 py-8 text-center text-on-brand">
            {mark(
              "service_final_offer",
              <p className={`text-xl font-semibold ${v("service_final_offer") ? "" : "italic opacity-70"}`}>
                {v("service_final_offer") || label("service_final_offer")}
              </p>,
            )}
            {mark(
              "service_final_trust",
              <p className={`text-sm ${v("service_final_trust") ? "opacity-90" : "italic opacity-70"}`}>
                {v("service_final_trust") || label("service_final_trust")}
              </p>,
            )}
            {buttons("service_final_button", "inverse")}
          </div>
          <span className="text-xs font-semibold uppercase tracking-wide text-ink-muted">
            {t(`${s}.otherServices`)}
          </span>
          {cards("service_other_services", "@sm:grid-cols-2 @xl:grid-cols-3", (item, i) => (
            <div key={i} className={box}>
              <span aria-hidden="true" className="mb-1 h-12 rounded-md bg-brand-soft" />
              <b>{item.title}</b>
              {lines(item.body)}
            </div>
          ))}
        </>
      );
      break;
    default:
      return null;
  }
  return <SitePreview label={t(`${k}.site.preview`)}>{body}</SitePreview>;
}
