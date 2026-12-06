import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("CandlestickChart", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "CandlestickChart" } } });
    await app.waitFor("label:Sample pack price");
  });

  test("the keys reach a candle and the readout gives its four prices", async () => {
    const app = await open("./charts.tsx", opts("CandlestickChart"));
    await app.waitFor("label:Probe candles");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:Probe d: open 2, high 3, low 1, close 2.5");
  });

  test("a candle whose range misses its body shows why", async () => {
    const app = await open("./charts.tsx", opts("CandleBad"));
    await app.waitFor("text:High and low must contain open and close: 1");
  });
});
