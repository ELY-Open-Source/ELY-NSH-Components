import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, storage: { only } });
const tabs = async (app: any, n: number) => { for (let i = 0; i < n; i++) await app.keyboard.press("tab"); };

describe("Countdown", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "Countdown" } });
    await app.waitFor("label:/./");
  });

  test("role and label: it reads the time left and reports the end once", async () => {
    const app = await open("./dates.tsx", opts("Countdown"));
    await app.waitFor("text:LAUNCH");
    await app.waitFor("text:ended=1", { timeout: 6000 });
    await new Promise((r) => setTimeout(r, 1500));
    await app.waitFor("text:ended=1");
  });

  test("it reports the end once per instant: A, then B, then A again ends twice", async () => {
    const app = await open("./dates.tsx", opts("CountdownSwap"));
    await app.waitFor("text:ended=2", { timeout: 4000 });
    await new Promise((r) => setTimeout(r, 1000));
    await app.waitFor("text:ended=2");
  });
});
