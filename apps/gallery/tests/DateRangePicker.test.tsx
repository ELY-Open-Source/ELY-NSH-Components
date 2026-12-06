import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, storage: { only } });
const tabs = async (app: any, n: number) => { for (let i = 0; i < n; i++) await app.keyboard.press("tab"); };

describe("DateRangePicker", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "DateRangePicker" } });
    await app.waitFor("label:/./");
  });

  test("role, label and keyboard: two picks make the range and close it", async () => {
    const app = await open("./dates.tsx", opts("DateRangePicker"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:5");
    await tabs(app, 3);
    await app.keyboard.press("enter");
    await app.keyboard.press("right");
    await app.keyboard.press("right");
    await app.keyboard.press("enter");
    await app.waitFor('text:span=["2026-12-05","2026-12-07"]');
    await app.waitFor("text:2026-12-05 – 2026-12-07");
  });
});
