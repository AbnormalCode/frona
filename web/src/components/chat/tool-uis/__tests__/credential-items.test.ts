import { describe, expect, it } from "vitest";
import { credentialItems } from "../credential-tool-ui";

describe("credentialItems", () => {
  it("returns an array unchanged", () => {
    const items = [{ query: "a", label: "A" }];
    expect(credentialItems(items)).toEqual(items);
  });

  it.each([undefined, null, "[]", "text", 3, { 0: { query: "a" } }])("returns [] for %j", (value) => {
    expect(credentialItems(value)).toEqual([]);
  });

  it("drops non-object entries", () => {
    expect(credentialItems([null, "x", { query: "a" }])).toEqual([{ query: "a" }]);
  });
});
