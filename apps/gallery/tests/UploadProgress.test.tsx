import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "UploadProgress" } };

describe("UploadProgress", () => {
  describe("pointer", () => {
    test("its demo mounts: rows under the total", async () => {
      const app = await open("./stage.tsx", { storage: { demo: "UploadProgress" } });
      await app.waitFor("label:night-drive.als: 62 percent");
    });

    test("the total follows the files: Retry finishing all of them reads 3 of 3", async () => {
      const app = await open("./files.tsx", opts);
      await app.waitFor("text:0 of 3 finished");
      await app.press("label:Retry");
      await app.waitFor("text:got=retry:2");
      await app.waitFor("text:3 of 3 finished");
    });
  });

  describe("keyboard", () => {
    test("r on the failed row retries it", async () => {
      const app = await open("./files.tsx", opts);
      await app.waitFor("text:0 of 3 finished");
      await app.keyboard.press("tab");
      await app.keyboard.press("end");
      await app.keyboard.press("r");
      await app.waitFor("text:got=retry:2");
    });
  });
});
