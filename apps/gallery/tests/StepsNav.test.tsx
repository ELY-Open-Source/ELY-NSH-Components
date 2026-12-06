import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("StepsNav", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "StepsNav" } } });
    await app.waitFor("label:/./");
  });

  test("a finished step goes back; a next step does nothing", async () => {
    const app = await open("./navs.tsx", opts("StepsNav"));
    let refused = false;
    try { await app.press("role:button[/Probe s4/]"); } catch { refused = true; }
    if (!refused) throw new Error("a future step took a press");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=step 0");
  });
});
