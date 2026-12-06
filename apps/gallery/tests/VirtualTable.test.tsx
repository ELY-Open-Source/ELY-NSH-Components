import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("VirtualTable", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "VirtualTable" } } });
    await app.waitFor("label:/./");
  });

  test("100,000 rows scroll, only the rows in view made", async () => {
    const app = await open("./data.tsx", opts("VirtualTable"));
    await app.waitFor("text:Probe row 0");
    expect(app.texts().filter((t) => t.startsWith("Probe row")).length).toBeLessThan(60);
    await app.scroll("label:Probe table", 4000);
    await app.waitFor("text:Probe row 0", { state: "gone" });
    await app.waitUntil(() => app.texts().some((t) => /^Probe row [1-9]\d+/.test(t)));
  });

  test("role, label and keyboard", async () => {
    const app = await open("./data.tsx", opts("VirtualTable"));
    await app.waitFor("label:Probe table");
    await app.keyboard.press("tab");
    await app.keyboard.press("down");
    await app.waitUntil(() => app.texts().some((t) => /^got=select \d+$/.test(t)));
    await app.press("text:Probe row 3");
    await app.waitFor("text:got=row 3");
  });
});
