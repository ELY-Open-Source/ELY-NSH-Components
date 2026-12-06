import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("RadioGroup", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "RadioGroup" } } });
    await app.waitFor("label:Meter");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("RadioGroup"));
    expect(app.shows("role:radio[RMS]")).toBe(true);
    await app.keyboard.press("tab");
    await app.keyboard.press("down");
    await app.waitFor("text:meter=RMS");
    await app.press("role:radio[LUFS]");
    await app.waitFor("text:meter=LUFS");
  });
});
