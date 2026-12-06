import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("QueryBuilder", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "QueryBuilder" } } });
    await app.waitFor("role:button[Add condition]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("QueryBuilder"));
    await app.press("role:button[Add condition]");
    await app.waitFor("text:cond=Track,equals,|all");
    await app.type("label:Value", "120");
    await app.waitFor("text:cond=Track,equals,120|all");
    expect(app.shows("role:button[Match any]")).toBe(false);
    await app.press("role:button[Add condition]");
    await app.waitFor("text:cond=Track,equals,120,Track,equals,|all");
    await app.press("role:button[Match any]");
    await app.waitFor("text:cond=Track,equals,120,Track,equals,|any");
  });
});
