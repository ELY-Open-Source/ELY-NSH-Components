import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "CodeEditor" } };

describe("CodeEditor", () => {
  test("role, label and keyboard: typing edits the code and reports the whole text", async () => {
    const app = await open("./editors.tsx", opts);
    await app.waitFor("label:/Probe code/");
    await app.type("label:/Probe code/", "fn");
    await app.waitFor("text:/got=code:.*fn/");
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "CodeEditor" } });
    await app.waitFor("label:/^Fade function/");
  });
});
