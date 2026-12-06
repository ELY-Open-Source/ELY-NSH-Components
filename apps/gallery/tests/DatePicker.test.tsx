import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, storage: { only } });
const tabs = async (app: any, n: number) => { for (let i = 0; i < n; i++) await app.keyboard.press("tab"); };

describe("DatePicker", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "DatePicker" } });
    await app.waitFor("label:/./");
  });

  test("role, label and keyboard: Return opens it, a day picked by keys closes it", async () => {
    const app = await open("./dates.tsx", opts("DatePicker"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:5");
    await tabs(app, 5);
    await app.keyboard.press("right");
    await app.keyboard.press("enter");
    await app.waitFor('text:date="2026-12-06"');
    await app.waitFor("text:2026-12-06");
    await app.waitFor("text:5", { state: "gone" });
  });
});
