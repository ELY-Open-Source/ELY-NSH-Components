import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("CardGrid", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "CardGrid" } } });
    await app.waitFor("label:/./");
  });

  test("Tab reaches the first card and Return presses it", async () => {
    const app = await open("./boards.tsx", opts("CardGrid"));
    await app.waitFor("text:PROBE PACK A");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=press 0");
  });

  test("a card reads its label, figure and text", async () => {
    const app = await open("./boards.tsx", opts("CardGrid"));
    await app.waitFor("role:button[Probe pack a, 024, Short]");
    await app.waitFor("text:024");
  });
});
