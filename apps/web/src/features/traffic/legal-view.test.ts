import type { LegalStep } from "@guru/api-client";
import { describe, expect, it } from "vitest";

import { cardTitle, checkAnswer, pageAction, pageResultKey, pendingLabel, toggleJurisdiction } from "./legal-view";

const step = (over: Partial<LegalStep>): LegalStep => ({
  id: "x",
  kind: "check",
  title: "",
  what: "",
  state: "not_started",
  result: null,
  guide: [],
  source_url: "",
  requirements: [],
  page: null,
  check: "",
  action: null,
  gate1_card: null,
  site_context: false,
  ...over,
});

const page = (state: NonNullable<LegalStep["page"]>["state"], service_contract = false): LegalStep["page"] => ({
  page: "privacy",
  name: "Политика",
  url: "",
  state,
  manual: state === "ready",
  service_contract,
  can_confirm: false,
  same_host: false,
  markers: [],
  found: [],
  missing: [],
  check: null,
});

describe("legal protection view", () => {
  it("keeps the chips in order", () => {
    expect(toggleJurisdiction(["ru"], "other")).toEqual(["ru", "other"]);
    expect(toggleJurisdiction(["eu", "ru"], "ge")).toEqual(["ru", "eu", "ge"]);
    expect(toggleJurisdiction(["ru", "eu"], "ru")).toEqual(["eu"]);
  });

  it("labels pending steps like live", () => {
    expect(pendingLabel(step({ kind: "https" }))).toBe("notChecked");
    expect(pendingLabel(step({ kind: "page" }))).toBe("notReady");
    expect(pendingLabel(step({ kind: "manual" }))).toBeNull();
    expect(pendingLabel(step({ kind: "page", state: "ready" }))).toBeNull();
  });

  it("says what a document needs next", () => {
    expect(pageResultKey(step({ page: page("no_url") }))).toBe("no_url");
    expect(pageResultKey(step({ page: page("ready") }))).toBe("manual");
    expect(pageResultKey(step({ page: page("ready", true) }))).toBe("contractDone");
    expect(pageAction(step({ page: page("no_url") }))).toBe("gate0");
    expect(pageAction(step({ page: page("other_host") }))).toBe("open");
    expect(pageAction(step({ page: page("ready") }))).toBeNull();
    expect(pageAction(step({ page: page("unchecked") }))).toBe("run");
    expect(pageAction(step({ page: page("no_answer") }))).toBe("run");
    expect(pageAction(step({ page: page("incomplete") }))).toBe("open");
    expect(pageAction(step({ page: page("manual_review") }))).toBe("open");
    expect(pageAction(step({ page: page("unavailable") }))).toBe("gate0");
    // Ready by the check, not by hand.
    const checked = { ...page("ready")!, manual: false };
    expect(pageResultKey(step({ page: checked }))).toBe("ready");
  });

  it("names the Gate 1 card like live", () => {
    expect(cardTitle("Контакты · Компания")).toBe("Контакты");
    expect(cardTitle("Публичная оферта")).toBe("Публичная оферта");
  });

  it("describes the last check of a page", () => {
    const p = page("unchecked")!;
    expect(checkAnswer(p)).toBe("never");
    const at = "2026-12-06T10:00:00Z";
    expect(checkAnswer({ ...p, check: { checked_at: at, available: true, code: 200 } })).toBe("ok");
    expect(checkAnswer({ ...p, check: { checked_at: at, available: false, code: 404 } })).toBe("code");
    expect(checkAnswer({ ...p, check: { checked_at: at, available: false, code: null } })).toBe("none");
  });
});
