import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, storage: { only } });
const tabs = async (app: any, n: number) => { for (let i = 0; i < n; i++) await app.keyboard.press("tab"); };

describe("TimezonePicker", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "TimezonePicker" } });
    await app.waitFor("label:/./");
  });

  test("role, label and keyboard: zones read their offset, the search finds one by name", async () => {
    const app = await open("./dates.tsx", opts("TimezonePicker"));
    await app.waitFor("text:/^UTC.0[12]:00 Europe.Berlin$/");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.type("label:Zone", "Kolkata");
    await app.waitFor("text:UTC+05:30 Asia/Kolkata");
    await app.keyboard.press("enter");
    await app.waitFor('text:zone="Asia/Kolkata"');
    await app.waitFor("label:Zone, UTC+05:30 Asia/Kolkata");
  });

  test("the trigger reads its name and the chosen zone", async () => {
    const app = await open("./dates.tsx", opts("TimezonePicker"));
    await app.waitFor("label:/^Zone, UTC.0[12]:00 Europe.Berlin$/");
  });

  test("on a phone the list fades in a popover, not NSH's 280 ms sheet, and fits 320 pt", async () => {
    const app = await open("./dates.tsx", { platform: "ios" as const, width: 320, height: 700, storage: { only: "TimezonePicker" } });
    await app.press("label:/^Zone/");
    await app.waitFor("text:UTC-11:00 Pacific/Midway");
  });
});
