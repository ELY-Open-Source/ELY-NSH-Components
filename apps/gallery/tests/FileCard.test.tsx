import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "FileCard" } };

describe("FileCard", () => {
  describe("pointer", () => {
    test("its demo mounts: name and size", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "FileCard" } });
      await app.waitFor("label:kick-stem.wav, 4.5 MB");
    });

    test("a failed file says why; Retry and Remove report", async () => {
      const app = await open("./files.tsx", opts);
      await app.waitFor("role:button[bass.wav, 1.0 KB, Too large]");
      await app.press("label:Retry");
      await app.waitFor("text:got=retry");
      await app.press("label:Remove bass.wav");
      await app.waitFor("text:got=remove");
    });

    test("a disabled card takes no press", async () => {
      const app = await open("./files.tsx", { ...opts, storage: { only: "FileCardOff" } });
      await app.waitFor("label:kick.wav, 2.0 KB");
      await app.press("label:kick.wav, 2.0 KB").catch(() => {});
      await app.waitFor("text:got=none");
    });
  });

  describe("keyboard", () => {
    test("the card is a stop and Return presses it", async () => {
      const app = await open("./files.tsx", opts);
      await app.waitFor("label:bass.wav, 1.0 KB, Too large");
      await app.keyboard.press("tab");
      await app.keyboard.press("enter");
      await app.waitFor("text:got=press");
    });
  });
});
