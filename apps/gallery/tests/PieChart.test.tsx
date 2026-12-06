import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("PieChart", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "PieChart" } } });
    await app.waitFor("label:Mix share by bus");
  });

  test("the keys step through it and the readout names what is in hand", async () => {
    const app = await open("./charts.tsx", opts("PieChart"));
    await app.waitFor("label:Probe pie");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe x: 3, 75%/");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe y: 1, 25%/");
  });

  test("each slice is named outside its edge", async () => {
    const app = await open("./charts.tsx", opts("PieChart"));
    await app.waitFor("text:/Probe x/i");
    await app.waitFor("text:/Probe y/i");
  });

  test("a negative amount shows why instead of a chart", async () => {
    const app = await open("./charts.tsx", opts("PieBad"));
    await app.waitFor("text:Negative value in Probe neg");
  });

  test("a renamed slice renames its label in place", async () => {
    const app = await open("./charts.tsx", opts("PieRename"));
    await app.waitFor("text:/PROBE ORIG/i");
    await app.waitFor("text:/PROBE RENAMED/i");
  });

  test("a slice that drops to zero lets go of its reading", async () => {
    const app = await open("./charts.tsx", opts("PieGone"));
    await app.waitFor("label:Probe pie");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe first: 2/");
    await app.waitUntil(() => !app.shows("text:/Probe first: /"));
  });
});
