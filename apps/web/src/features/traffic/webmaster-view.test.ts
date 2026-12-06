import type { WebmasterService, WebmasterStep } from "@guru/api-client";
import { describe, expect, it } from "vitest";

import { webmasterHistory, webmasterMarker, webmasterStateKey, webmasterStepView } from "./webmaster-view";

const step = (over: Partial<WebmasterStep>): WebmasterStep => ({
  id: "s11",
  number: "1.1",
  manual: true,
  state: "not_started",
  ...over,
});
const service = (over: Partial<WebmasterService> = {}) =>
  ({ site_target: true, https_confirmed: false, ...over }) as WebmasterService;

describe("Яндекс Вебмастер · Компания", () => {
  it("asks for the observation until a step is confirmed", () => {
    const v = webmasterStepView(step({}), service());
    expect(v).toEqual({
      labelKey: "traffic.status.not_started",
      factKeys: ["traffic.webmaster.fact.connection"],
      action: true,
      confirm: true,
      reset: false,
    });
    // Without a site the confirmation is not offered.
    expect(webmasterStepView(step({}), service({ site_target: false })).confirm).toBe(false);
  });

  it("shows a confirmed step with the domain check", () => {
    const v = webmasterStepView(step({ state: "ready", result: "done" }), service({ https_confirmed: true }));
    expect(v.factKeys).toEqual(["traffic.webmaster.fact.confirmed", "traffic.webmaster.fact.https"]);
    expect([v.action, v.confirm, v.reset]).toEqual([false, false, true]);
    expect(webmasterStepView(step({ id: "s12", state: "ready" }), service({ https_confirmed: true })).factKeys).toEqual(
      ["traffic.webmaster.fact.confirmed"],
    );
  });

  it("leaves the automatic checks waiting", () => {
    const v = webmasterStepView(step({ id: "s22", manual: false }), service());
    expect(v.labelKey).toBe("traffic.webmaster.actionNeeded");
    expect(v.factKeys).toEqual(["traffic.webmaster.fact.notRun"]);
    expect(webmasterStepView(step({ state: "not_needed" }), service()).factKeys).toEqual([
      "traffic.webmaster.fact.notNeeded",
    ]);
  });

  it("labels states and markers like live", () => {
    expect(webmasterStateKey("needs_check")).toBe("traffic.needsCheck");
    expect(webmasterStateKey("recheck")).toBe("traffic.status.recheck");
    expect(webmasterMarker("ready")).toBe("✓");
    expect(webmasterMarker("problem")).toBe("!");
    expect(webmasterMarker("in_progress")).toBe("");
  });

  it("prints the saved mark", () => {
    expect(webmasterHistory(step({}))).toBe("{}");
    expect(JSON.parse(webmasterHistory(step({ result: "review", made_for: '["https://a.ru",""]' })))).toEqual({
      result: "pending",
      fingerprint: '["https://a.ru",""]',
    });
  });
});
