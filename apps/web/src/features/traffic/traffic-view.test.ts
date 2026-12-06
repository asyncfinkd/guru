import type { TrafficService, TrafficServiceStep } from "@guru/api-client";
import { describe, expect, it } from "vitest";

import { currentStep, sectionProgress, stepNumber, stepOffsets, stepTitle } from "./traffic-view";

const step = (id: string, done: boolean, title = "", state?: TrafficServiceStep["state"]): TrafficServiceStep => ({
  id,
  title,
  what: `what ${id}`,
  where: "",
  check: "",
  source_url: "",
  troubleshooting: "",
  reconciliation: "",
  guide: [],
  site_context: false,
  state: state ?? (done ? "ready" : "not_started"),
  result: done ? "done" : null,
  ok_label: "",
  fail_label: "",
  needs_crm: false,
  markdown: "",
  review: false,
});

describe("traffic readiness view", () => {
  it("titles and numbers steps like live", () => {
    expect(stepTitle(step("a", false, "Title"))).toBe("Title");
    expect(stepTitle(step("a", false))).toBe("what a");
    expect(stepNumber(false, 0, 2)).toBe("03");
    expect(stepNumber(true, 1, 0)).toBe("2.1");
  });

  it("counts a section", () => {
    expect(sectionProgress([step("a", true), step("b", false)], false)).toEqual({
      done: 1,
      total: 2,
      status: "in_progress",
    });
    expect(sectionProgress([step("a", true)], false).status).toBe("ready");
    expect(sectionProgress([step("a", false, "", "needs_check")], false).status).toBe("in_progress");
    expect(sectionProgress([step("a", true), step("b", false, "", "problem")], false).status).toBe("problem");
    expect(sectionProgress([step("a", true)], true)).toEqual({
      done: 0,
      total: 1,
      status: "not_needed",
    });
  });

  it("keeps counting across titled groups", () => {
    const service = {
      sections: [
        { title: "a", steps: [step("a", false), step("b", false), step("c", false)] },
        { title: "b", steps: [step("d", false)] },
      ],
    } as TrafficService;
    expect(stepOffsets(service)).toEqual([0, 3]);
  });

  it("opens the first step that is not done", () => {
    const service = {
      status: "in_progress",
      sections: [{ title: "", steps: [step("a", true), step("b", false)] }],
    } as TrafficService;
    expect(currentStep(service)).toBe("b");
    expect(currentStep({ ...service, status: "not_needed" })).toBeNull();
  });
});
