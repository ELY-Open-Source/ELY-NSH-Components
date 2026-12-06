import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "FileList" } };

describe("FileList", () => {
  describe("pointer", () => {
    test("its demo mounts: five files", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "FileList" } });
      await app.waitFor("label:notes.txt, 48 B");
    });

    test("rows say progress; Remove takes the file out", async () => {
      const app = await open("./files.tsx", opts);
      await app.waitFor("label:snare.wav: 50 percent");
      await app.press("label:Remove kick.wav");
      await app.waitFor("text:got=remove:0");
    });
  });

  describe("keyboard", () => {
    test("the list is one stop: End reaches the last of 100 rows, Return presses it, Delete removes it", async () => {
      const app = await open("./files.tsx", { ...opts, storage: { only: "FileList100" } });
      await app.waitFor("label:Take 1.wav, 1.0 KB");
      await app.keyboard.press("tab");
      await app.keyboard.press("end");
      await app.waitFor("label:Take 100.wav, 1.0 KB");
      await app.keyboard.press("enter");
      await app.waitFor("text:got=press:99");
      await app.keyboard.press("delete");
      await app.waitFor("text:got=remove:99");
    });
  });
});
