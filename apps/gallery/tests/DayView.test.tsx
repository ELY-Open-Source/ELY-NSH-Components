import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });
const tabs = async (app: any, n: number) => { for (let i = 0; i < n; i++) await app.keyboard.press("tab"); };

describe("DayView", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "DayView" } } });
    await app.waitFor("label:/./");
  });

  test("role, label and keyboard: one day, its overlapping events side by side and reachable", async () => {
    const app = await open("./dates.tsx", opts("DayView"));
    await app.waitFor("text:Mix");
    expect(await app.texts()).not.toContain("Master");
    await tabs(app, 2);
    await app.keyboard.press("enter");
    await app.waitFor('text:pressed="call"');
  });
});
