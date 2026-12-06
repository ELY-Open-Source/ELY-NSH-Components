import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } }, clock: {} });

describe("EditableTable", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "EditableTable" } }, clock: {} });
    await app.waitFor("label:/./");
  });

  test("a pressed cell edits in the field under the table, and Return reports it once", async () => {
    const app = await open("./data.tsx", opts("EditableTable"));
    await app.press("text:Snare");
    await app.type("label:Edit Probe name, row 2", " 2\n");
    await app.waitFor("text:got=edit 1 name Snare 2 #1");
    await app.keyboard.press("tab");
    await app.wait(100);
    expect(app.shows("text:got=edit 1 name Snare 2 #1")).toBe(true);
  });

  test("an unchanged cell reports nothing", async () => {
    const app = await open("./data.tsx", opts("EditableTable"));
    await app.press("text:Kick");
    await app.type("label:Edit Probe name, row 1", "\n");
    await app.wait(100);
    expect(app.shows("text:got=none")).toBe(true);
  });

  test("the arrows move the edited cell", async () => {
    const app = await open("./data.tsx", opts("EditableTable"));
    await app.press("text:Kick");
    await app.waitFor("label:Edit Probe name, row 1");
    await app.keyboard.press("down");
    await app.waitFor("label:Edit Probe name, row 2");
  });

  test("an app update to the cell under edit replaces the draft", async () => {
    const app = await open("./data.tsx", opts("EditableTable"));
    await app.press("text:Snare");
    await app.waitFor("label:Edit Probe name, row 2");
    await app.press("role:button[Probe bump]");
    await app.waitFor("text:Snare X");
    await app.type("label:Edit Probe name, row 2", "\n");
    await app.wait(100);
    expect(app.shows("text:got=none")).toBe(true);
  });

  test("leaving the field by Tab commits the draft", async () => {
    const app = await open("./data.tsx", opts("EditableTable"));
    await app.press("text:Snare");
    await app.type("label:Edit Probe name, row 2", " 3");
    await app.keyboard.press("tab");
    await app.waitFor("text:got=edit 1 name Snare 3 #1");
  });

  test("selecting another cell commits the draft", async () => {
    const app = await open("./data.tsx", opts("EditableTable"));
    await app.press("text:Snare");
    await app.type("label:Edit Probe name, row 2", " 4");
    await app.press("text:Kick");
    await app.waitFor("text:got=edit 1 name Snare 4 #1");
  });

  test("a change the app rejects reports again on the next Return", async () => {
    const app = await open("./data.tsx", opts("EditableTable"));
    await app.press("text:Snare");
    await app.type("label:Edit Probe name, row 2", " reject\n");
    await app.waitFor("text:got=edit 1 name Snare reject #1");
    await app.type("label:Edit Probe name, row 2", "\n");
    await app.waitFor("text:got=edit 1 name Snare reject #2");
  });

  test("Escape reverts the draft, so leaving reports nothing", async () => {
    const app = await open("./data.tsx", opts("EditableTable"));
    await app.press("text:Snare");
    await app.type("label:Edit Probe name, row 2", " 5");
    await app.keyboard.press("escape");
    await app.keyboard.press("tab");
    await app.wait(100);
    expect(app.shows("text:got=none")).toBe(true);
  });

  test("with a fixed column, the field edits the pressed cell's own column", async () => {
    const app = await open("./data.tsx", opts("EditablePinned"));
    await app.press("text:Kick");
    await app.waitFor("label:Edit Probe name, row 1");
    await app.type("label:Edit Probe name, row 1", " 2\n");
    await app.waitFor("text:got=edit 0 name Kick 2 #1");
  });

  test("a withheld draft stays with its own cell when another cell shows the same text", async () => {
    const app = await open("./data.tsx", opts("EditableSame"));
    await app.press("text:Same >> nth=0");
    await app.type("label:Edit Probe name, row 1", " edited");
    await app.keyboard.press("shift+tab");
    await app.waitFor("text:got=edit 0 name Same edited #1");
    await app.keyboard.press("down");
    await app.waitFor("label:Edit Probe name, row 2");
    await app.type("label:Edit Probe name, row 2", "\n");
    await app.wait(100);
    expect(app.shows("text:got=edit 0 name Same edited #1")).toBe(true);
  });

  test("one Return on a withheld change reports once", async () => {
    const app = await open("./data.tsx", opts("EditableTable"));
    await app.press("text:Snare");
    await app.type("label:Edit Probe name, row 2", " reject");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=edit 1 name Snare reject #1");
    await app.wait(150);
    expect(app.shows("text:got=edit 1 name Snare reject #1")).toBe(true);
  });

  test("Escape reaches the app once focus leaves the editor", async () => {
    const app = await open("./data.tsx", opts("EditableSame"));
    await app.press("text:Same >> nth=0");
    await app.waitFor("label:Edit Probe name, row 1");
    await app.type("label:Probe outside", "x");
    await app.keyboard.press("escape");
    await app.waitFor("text:/got=escape app/");
  });
});
