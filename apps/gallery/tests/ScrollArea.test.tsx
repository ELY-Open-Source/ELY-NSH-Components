import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, host: { params: { only } } });

describe("ScrollArea", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ScrollArea" } } });
    await app.waitFor("text:Take 01");
    await app.waitFor("role:region[Takes]");
  });

  test("is a native scroll view that scrolls its content", async () => {
    const app = await open("./layout.tsx", opts("ScrollArea"));
    await app.waitFor("text:Row 0");
    await app.scroll("text:Row 0", 600);
  });

  test("a named, overflowing region is a Tab stop of its own", async () => {
    const app = await open("./layout.tsx", opts("ScrollKeys"));
    await app.waitFor("role:region[Probe rows]");
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:after=1");
  });

  test("content that fits, or no name, makes no Tab stop", async () => {
    const app = await open("./layout.tsx", opts("ScrollFits"));
    await app.waitFor("role:region[Probe rows]");
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:after=1");
  });
});
