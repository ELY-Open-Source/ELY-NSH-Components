import { describe, open, test } from "nsh/test";

const other = { platform: "macos" as const, width: 900, height: 900, storage: { only: "FilePreviewOther" } };

describe("FilePreview", () => {
  describe("pointer", () => {
    test("its demo mounts: the text file's lines", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "FilePreview" } });
      await app.waitFor("text:NOTES.TXT");
      await app.waitFor("label:notes.txt");
    });

    test("a local file with no preview offers Show in folder on a desktop", async () => {
      const app = await open("./files.tsx", other);
      await app.waitFor("text:No preview available");
      await app.waitFor("role:button[Show in folder]");
    });

    test("off the desktop a local file offers nothing it cannot do", async () => {
      const app = await open("./files.tsx", { ...other, platform: "android", width: 400, height: 800 });
      await app.waitFor("text:No preview available");
      await app.waitUntil(() => !app.shows("role:button[Open]") && !app.shows("role:button[Show in folder]"));
    });
  });

  describe("keyboard", () => {
    test("Show in folder is a key stop", async () => {
      const app = await open("./files.tsx", other);
      await app.keyboard.press("tab");
      await app.waitFor("role:button[Show in folder]");
    });
  });
});
