import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "FileUpload" } };

describe("FileUpload", () => {
  describe("pointer", () => {
    test("its demo mounts: the label over Choose files", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "FileUpload" } });
      await app.waitFor("text:SESSION UPLOADS");
      await app.waitFor("label:Choose files");
    });

    test("the demo lists what is dropped on it", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "FileUpload" } });
      await app.dropFiles("label:Choose files", ["file:///a/new%20take.wav", "C:\\Takes\\kick.wav"]);
      await app.waitFor("label:/^new take.wav/");
      await app.waitFor("label:/^kick.wav/");
    });

    test("dropped files of other types are left out and counted", async () => {
      const app = await open("./files.tsx", opts);
      await app.waitFor("role:button[Choose files]");
      await app.dropFiles("label:Choose files", ["file:///a/kick.wav", "file:///a/cover.png"]);
      await app.waitFor("text:got=pick:file:///a/kick.wav");
      await app.waitFor("text:Files skipped, type not accepted: 1");
    });

    test("a native name is not decoded: take.%77av is no wav", async () => {
      const app = await open("./files.tsx", opts);
      await app.dropFiles("label:Choose files", ["C:\\Art\\take.%77av"]);
      await app.waitFor("text:Files skipped, type not accepted: 1");
      await app.waitFor("text:got=none");
    });
  });

  describe("keyboard", () => {
    test("Choose files is a key stop", async () => {
      const app = await open("./files.tsx", opts);
      await app.keyboard.press("tab");
      await app.waitFor("role:button[Choose files]");
    });
  });
});
