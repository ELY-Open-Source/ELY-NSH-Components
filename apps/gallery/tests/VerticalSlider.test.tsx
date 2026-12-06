import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("VerticalSlider", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "VerticalSlider" } } });
    await app.waitFor("label:Fader");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./numbers.tsx", opts("VerticalSlider"));
    await app.keyboard.press("tab");
    await app.keyboard.press("up");
    await app.waitFor("text:gain=51");
  });
});
