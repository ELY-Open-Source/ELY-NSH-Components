import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("VirtualList", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "VirtualList" } } });
    await app.waitFor("role:group");
  });

  test("100,000 rows scroll, only the rows in view made", async () => {
    const app = await open("./data.tsx", opts("VirtualList"));
    await app.waitFor("text:Probe item 0");
    expect(app.texts().filter((t) => t.startsWith("Probe item")).length).toBeLessThan(60);
    await app.scroll("role:group[Probe list]", 4000);
    await app.waitFor("text:Probe item 0", { state: "gone" });
    await app.waitUntil(() => app.texts().some((t) => /^Probe item [1-9]\d+/.test(t)));
  });

  test("role, label and keyboard", async () => {
    const app = await open("./data.tsx", opts("VirtualList"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=press 0");
    await app.press("role:button[Probe item 2]");
    await app.waitFor("text:got=press 2");
  });
});
