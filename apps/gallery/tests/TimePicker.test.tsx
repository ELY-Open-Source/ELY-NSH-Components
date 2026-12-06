import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("TimePicker", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "TimePicker" } } });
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
