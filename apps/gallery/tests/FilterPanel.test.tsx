import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("FilterPanel", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "FilterPanel" } } });
    await app.waitFor("role:checkbox[Vocals]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("FilterPanel"));
    await app.waitFor("role:group[Probe panel]");
    await app.press("role:checkbox[A]");
    await app.press("role:checkbox[C]");
    expect(app.shows("text:panel=")).toBe(true);
    await app.press("role:button[Apply]");
    await app.waitFor("text:panel=A,C");
    await app.press("role:button[Reset]");
    await app.press("role:button[Apply]");
    await app.waitFor("text:panel=");
  });
});
