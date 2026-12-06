import { describe, open, test } from "nsh/test";

const desk = { platform: "macos" as const, storage: { demo: "MiniPlayer" } };

describe("MiniPlayer", () => {
  describe("pointer", () => {
    test("its demo mounts: one row named for its track", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "MiniPlayer" } });
      await app.waitFor("role:group[Low tide]");
      await app.waitFor("role:button[Play]");
      await app.waitFor("role:button[Next track]");
    });

    test("Play toggles to Pause", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "MiniPlayer" } });
      await app.press("role:button[Play]");
      await app.waitFor("role:button[Pause]");
    });
  });

  describe("keyboard", () => {
    test("Tab reaches play, Return toggles it to pause", async () => {
      const app = await open("./stage.tsx", desk);
      await app.waitFor("role:button[Play]");
      for (let i = 0; i < 1; i++) await app.keyboard.press("tab");
      await app.keyboard.press("enter");
      await app.waitFor("role:button[Pause]");
    });
  });
});
