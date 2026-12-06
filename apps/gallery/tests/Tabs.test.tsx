import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("Tabs", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Tabs" } } });
    await app.waitFor("label:/./");
  });

  test("the arrows move between tabs and select them", async () => {
    const app = await open("./navs.tsx", opts("Tabs"));
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.waitFor("text:got=tab b");
    await app.waitFor("text:Probe panel b");
  });
});
