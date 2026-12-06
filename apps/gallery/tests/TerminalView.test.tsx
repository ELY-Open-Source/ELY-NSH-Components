import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "TerminalView" } };

describe("TerminalView", () => {
  test("role, label and keyboard: Return on the command line reports the command and empties the line", async () => {
    const app = await open("./editing.tsx", opts);
    await app.waitFor("label:/Probe ready$/");
    await app.type("label:Command", "render\n");
    await app.waitFor("text:got=command:render");
    await app.waitFor("label:/\\$ render$/");
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "TerminalView" } });
    await app.waitFor("label:/Done in 4\\.2 s$/");
  });
});
