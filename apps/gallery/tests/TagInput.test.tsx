import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("TagInput", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "TagInput" } } });
    await app.waitFor("label:Genres");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("TagInput"));
    await app.keyboard.press("tab");
    await app.type("label:Tags", "snare\n");
    await app.waitFor("text:tags=kick,snare");
    await app.type("label:Tags", "hat,");
    await app.waitFor("text:tags=kick,snare,hat");
    await app.keyboard.press("backspace");
    await app.waitFor("text:tags=kick,snare");
    await app.press("role:button[Remove kick]");
    await app.waitFor("text:tags=snare");
  });
});
