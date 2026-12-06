import { describe, open, test } from "nsh/test";

const desk = { platform: "macos" as const, width: 900, height: 900, storage: { demo: "AudioPlayer" } };

describe("AudioPlayer", () => {
  describe("pointer", () => {
    test("its demo mounts: a named group with play, a scrubber and the time", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "AudioPlayer" } });
      await app.waitFor("role:group[Night drive]");
      await app.waitFor("role:button[Play]");
      await app.waitFor("label:/^Position/");
    });

    test("Play toggles to Pause", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "AudioPlayer" } });
      await app.press("role:button[Play]");
      await app.waitFor("role:button[Pause]");
    });
  });

  describe("keyboard", () => {
    test("Tab reaches play, Return toggles it to pause", async () => {
      const app = await open("./stage.tsx", desk);
      await app.waitFor("role:button[Play]");
      for (let i = 0; i < 2; i++) await app.keyboard.press("tab");
      await app.keyboard.press("enter");
      await app.waitFor("role:button[Pause]");
    });
  });
});
