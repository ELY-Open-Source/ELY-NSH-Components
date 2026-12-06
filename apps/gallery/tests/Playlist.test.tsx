import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "Playlist" } };

describe("Playlist", () => {
  describe("pointer", () => {
    test("its demo mounts: the first track playing", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "Playlist" } });
      await app.waitFor("label:1. Night drive, 3:42, playing");
      await app.waitFor("label:2. Low tide, 4:05");
    });

    test("a press plays the track", async () => {
      const app = await open("./players.tsx", opts);
      await app.press("label:3. C, 3:00");
      await app.waitFor("text:track=2");
      await app.waitFor("label:3. C, 3:00, playing");
    });
  });

  describe("keyboard", () => {
    test("Tab to the tracks, Down to the next, Return plays it", async () => {
      const app = await open("./players.tsx", opts);
      await app.waitFor("label:1. A, 1:00");
      await app.keyboard.press("tab");
      await app.keyboard.press("down");
      await app.keyboard.press("enter");
      await app.waitFor("text:track=1");
      await app.waitFor("label:2. B, 2:00, playing");
    });

    test("in 400 tracks End reaches the last and Page Up goes back a page", async () => {
      const app = await open("./players.tsx", { ...opts, storage: { only: "Playlist400" } });
      await app.waitFor("label:1. Track 1, 1:00");
      await app.keyboard.press("tab");
      await app.keyboard.press("end");
      await app.waitFor("label:400. Track 400, 1:00");
      await app.keyboard.press("enter");
      await app.waitFor("text:track=399");
      await app.keyboard.press("pageup");
      await app.keyboard.press("enter");
      await app.waitFor("text:/^track=3[78][0-9]$/");
    });
  });
});
