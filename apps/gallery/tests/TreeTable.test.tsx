import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("TreeTable", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "TreeTable" } } });
    await app.waitFor("label:/./");
  });

  test("a press on a parent row opens and closes it", async () => {
    const app = await open("./data.tsx", opts("TreeTable"));
    await app.waitFor("text:Probe folder");
    expect(app.shows("text:Probe leaf")).toBe(false);
    await app.press("text:Probe folder");
    await app.waitFor("text:got=toggle a true");
    await app.waitFor("text:Probe leaf");
    await app.press("text:Probe folder");
    await app.waitFor("text:got=toggle a false");
    await app.waitFor("text:Probe leaf", { state: "gone" });
  });

  test("Tab reaches the table; Right opens the selected row and Left closes it", async () => {
    const app = await open("./data.tsx", opts("TreeTable"));
    await app.waitFor("text:Probe folder");
    await app.keyboard.press("tab");
    await app.keyboard.press("down");
    await app.keyboard.press("right");
    await app.waitFor("text:got=toggle a true");
    await app.keyboard.press("left");
    await app.waitFor("text:got=toggle a false");
  });
});
