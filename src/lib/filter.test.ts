import { describe, expect, it } from "vitest";
import { blankCard } from "./cards";
import { bucketOf, filterCards, filterCounts } from "./filter";

const cards = [
  blankCard("a", "Ubuntu.ISO", "downloading"),
  blankCard("b", "holiday.mp4", "complete"),
  blankCard("c", "notes.pdf", "queued"),
  blankCard("d", "broken.zip", "error"),
  blankCard("e", "movie.mp4", "paused"),
];

describe("bucketOf", () => {
  it("maps every status to a bucket", () => {
    expect(bucketOf("downloading")).toBe("active");
    expect(bucketOf("muxing")).toBe("active");
    expect(bucketOf("paused")).toBe("waiting");
    expect(bucketOf("scheduled")).toBe("waiting");
    expect(bucketOf("complete")).toBe("done");
    expect(bucketOf("interrupted")).toBe("failed");
    expect(bucketOf("canceled")).toBe("failed");
    expect(bucketOf("something-new")).toBe("active");
  });
});

describe("filterCards", () => {
  it("returns everything for all + empty query", () => {
    expect(filterCards(cards, "all", "  ")).toHaveLength(5);
  });
  it("filters by status bucket", () => {
    expect(filterCards(cards, "waiting", "").map((c) => c.id)).toEqual(["c", "e"]);
    expect(filterCards(cards, "done", "").map((c) => c.id)).toEqual(["b"]);
  });
  it("searches file names case-insensitively", () => {
    expect(filterCards(cards, "all", "UBUNTU").map((c) => c.id)).toEqual(["a"]);
    expect(filterCards(cards, "all", ".mp4").map((c) => c.id)).toEqual(["b", "e"]);
  });
  it("combines status and query", () => {
    expect(filterCards(cards, "done", "mp4").map((c) => c.id)).toEqual(["b"]);
    expect(filterCards(cards, "failed", "mp4")).toEqual([]);
  });
});

describe("filterCounts", () => {
  it("counts per bucket", () => {
    expect(filterCounts(cards)).toEqual({ all: 5, active: 1, waiting: 2, done: 1, failed: 1 });
  });
});
