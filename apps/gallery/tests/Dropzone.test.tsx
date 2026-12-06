import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "Dropzone" } };

describe("Dropzone", () => {
  describe("pointer", () => {
    test("its demo mounts: the drop area", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "Dropzone" } });
      await app.waitFor("role:button[Drop stems]");
      await app.waitFor("text:Drop files");
    });

    test("the area takes dropped files", async () => {
      const app = await open("./files.tsx", opts);
      await app.dropFiles("role:button[Probe]", ["file:///a/Night%20drive.wav", "file:///a/b.wav"]);
      await app.waitFor("text:got=pick:file:///a/Night%20drive.wav,file:///a/b.wav");
    });

    test("disabled, it takes no drop and no press", async () => {
      const app = await open("./files.tsx", { ...opts, storage: { only: "FileUploadOff" } });
      await app.waitFor("label:Probe");
      await app.dropFiles("label:Probe", ["file:///a/b.wav"]).catch(() => {});
      await app.press("label:Probe").catch(() => {});
      await app.waitFor("text:got=none");
    });
  });

  describe("keyboard", () => {
    test("the area is a key stop", async () => {
      const app = await open("./files.tsx", opts);
      await app.keyboard.press("tab");
      await app.waitFor("role:button[Probe]");
    });
  });
});
