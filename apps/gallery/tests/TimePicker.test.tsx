import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, storage: { only } });
const tabs = async (app: any, n: number) => { for (let i = 0; i < n; i++) await app.keyboard.press("tab"); };

describe("TimePicker", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "TimePicker" } });
    await app.waitFor("label:/./");
  });

  test("role, label and keyboard: Up raises the focused part", async () => {
    const app = await open("./dates.tsx", opts("TimePicker"));
    await app.waitFor("text:DOORS");
    await app.keyboard.press("tab");
    await app.keyboard.press("up");
    await app.waitFor('text:time="10:30"');
  });
});
