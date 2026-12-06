import type { LegalStep } from "@guru/api-client";
import { describe, expect, it } from "vitest";

import { pageAction, pageResultKey, pendingLabel, toggleJurisdiction } from "./legal-view";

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
  });
});
