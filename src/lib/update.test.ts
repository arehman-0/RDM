import { describe, expect, it } from "vitest";
import { describeUpdate } from "./update";

const base = { current: "0.1.0", latest: "0.1.0", available: false, url: "https://x", notes: "" };

describe("describeUpdate", () => {
  it("reports up to date", () => {
    expect(describeUpdate(base)).toBe("You're up to date (version 0.1.0).");
  });
  it("reports a newer version", () => {
    expect(describeUpdate({ ...base, latest: "0.2.0", available: true })).toBe(
      "Version 0.2.0 is available (you have 0.1.0).",
    );
  });
});
