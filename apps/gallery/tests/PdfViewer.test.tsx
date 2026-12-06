import { describe, open, test } from "nsh/test";

describe("PdfViewer", () => {
  describe("pointer", () => {
    test("its demo mounts: the sheet in a web view", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "PdfViewer" } });
      await app.waitFor("label:Session sheet");
    });

    test("on Android a web PDF opens in its app", async () => {
      const app = await open("./files.tsx", { platform: "android", width: 400, height: 800, storage: { only: "PdfViewer" } });
      await app.waitFor("text:No preview available");
      await app.waitFor("role:button[Open]");
    });

    test("on Android a local PDF offers no Open the platform would refuse", async () => {
      const app = await open("./files.tsx", { platform: "android", width: 400, height: 800, storage: { only: "PdfLocal" } });
      await app.waitFor("text:No preview available");
      await app.waitUntil(() => !app.shows("role:button[Open]"));
    });
  });

  describe("keyboard", () => {
    test("a group named for the file", async () => {
      const app = await open("./files.tsx", { platform: "macos", width: 900, height: 900, storage: { only: "PdfViewer" } });
      await app.waitFor("role:group[Probe sheet]");
    });
  });
});
