import { describe, open, test } from "nsh/test";

const opts = { platform: "macos" as const, width: 900, height: 900, storage: { only: "SpreadsheetGrid" } };

describe("SpreadsheetGrid", () => {
  test("a pressed cell edits under its reference, Return reports it", async () => {
    const app = await open("./editing.tsx", opts);
    await app.press("text:Snare");
    await app.type("label:Edit A2", " 2\n");
    await app.waitFor("text:got=cell:1,track,Snare 2");
  });

  test("role, label and keyboard: the arrows move the edited cell and its reference", async () => {
    const app = await open("./editing.tsx", opts);
    await app.press("text:Kick");
    await app.waitFor("label:Edit A1");
    await app.keyboard.press("down");
    await app.waitFor("label:Edit A2");
  });

  test("the gallery demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "SpreadsheetGrid" } });
    await app.waitFor("text:Kick");
  });
});
