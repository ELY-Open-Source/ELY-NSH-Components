import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, storage: { only } });
const tabs = async (app: any, n: number) => { for (let i = 0; i < n; i++) await app.keyboard.press("tab"); };

describe("WeekView", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "WeekView" } });
    await app.waitFor("label:/./");
  });

  test("role, label and keyboard: events are Tab stops by time; a bad event is reported, not drawn", async () => {
    const app = await open("./dates.tsx", opts("WeekView"));
    await app.waitFor("text:Events without a valid time span: 1");
    for (const id of ["mix", "call", "master"]) {
      await app.keyboard.press("tab");
      await app.keyboard.press("enter");
      await app.waitFor(`text:pressed="${id}"`);
    }
    expect(await app.texts()).not.toContain("Broken");
  });

  test("an event shorter than a minute is drawn and pressable", async () => {
    const app = await open("./dates.tsx", opts("WeekSeconds"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor('text:pressed="tick"');
  });
});
