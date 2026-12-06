import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "ImageUploader" } };

describe("ImageUploader", () => {
  describe("pointer", () => {
    test("its demo mounts: the tile under its label", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "ImageUploader" } });
      await app.waitFor("role:button[Session photos]");
    });

    test("one image is taken; the extra and the refused type are counted apart", async () => {
      const app = await open("./files.tsx", opts);
      await app.dropFiles("role:button[Probe]", ["file:///a/one.png", "file:///a/two.png", "file:///a/mix.wav"]);
      await app.waitFor("text:got=pick:file:///a/one.png");
      await app.waitFor("text:/Files skipped, type not accepted: 1/");
      await app.waitFor("text:/Only one file allowed, skipped: 1/");
    });
  });

  describe("keyboard", () => {
    test("the tile is a key stop", async () => {
      const app = await open("./files.tsx", opts);
      await app.keyboard.press("tab");
      await app.waitFor("role:button[Probe]");
    });
  });
});
