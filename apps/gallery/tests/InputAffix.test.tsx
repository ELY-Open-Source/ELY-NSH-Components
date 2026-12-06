import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("InputAffix", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "InputAffix" } } });
    await app.waitFor("label:Tempo");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("InputAffix"));
    expect(app.shows("text:BPM")).toBe(true);
    await app.keyboard.press("tab");
    await app.type("label:Tempo", "128");
    await app.waitFor("text:tempo=128");
  });
});
