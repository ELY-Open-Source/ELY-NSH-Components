import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "FileBrowser" } };

describe("FileBrowser", () => {
  describe("pointer", () => {
    test("its demo mounts; opening Stems shows what Stems holds", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "FileBrowser" } });
      await app.waitFor("label:Folder Stems");
      await app.press("label:Folder Stems");
      await app.waitFor("label:kick-stem.wav, 4.5 MB");
    });

    test("a press opens an entry", async () => {
      const app = await open("./files.tsx", opts);
      await app.press("label:kick.wav, 2.0 KB");
      await app.waitFor("text:got=open:1");
      await app.press("label:Folder Stems");
      await app.waitFor("text:got=open:0");
    });
  });

  describe("keyboard", () => {
    test("the rows are one stop: End reaches the last of 100, Return opens it", async () => {
      const app = await open("./files.tsx", { ...opts, storage: { only: "FileBrowser100" } });
      await app.waitFor("label:Take 1.wav, 1.0 KB");
      await app.keyboard.press("tab");
      await app.keyboard.press("tab");
      await app.keyboard.press("end");
      await app.waitFor("label:Take 100.wav, 1.0 KB");
      await app.keyboard.press("enter");
      await app.waitFor("text:got=open:99");
    });
  });
});
