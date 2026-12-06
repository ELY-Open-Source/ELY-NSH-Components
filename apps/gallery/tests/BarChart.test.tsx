import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("BarChart", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "BarChart" } } });
    await app.waitFor("label:Takes per instrument");
  });

  test("the keys step through it and the readout names what is in hand", async () => {
    const app = await open("./charts.tsx", opts("BarChart"));
    await app.waitFor("label:Probe bars");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe a: Probe s: 3, Probe t: −2/");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe b: Probe s: 1,820, Probe t: 4/");
  });
});
