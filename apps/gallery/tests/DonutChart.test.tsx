import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } }, clock: {} });

describe("DonutChart", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "DonutChart" } }, clock: {} });
    await app.waitFor("label:Disk usage by kind");
  });

  test("the keys step through it and the readout names what is in hand", async () => {
    const app = await open("./charts.tsx", opts("DonutChart"));
    await app.waitFor("label:Probe donut");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe x: 1,000/");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe y: 204/");
  });

  test("its middle holds the total", async () => {
    const app = await open("./charts.tsx", opts("DonutChart"));
    await app.waitFor("text:1,204");
  });

  test("a finger in the hole picks nothing", async () => {
    const app = await open("./charts.tsx", { platform: "ios" as const, width: 820, height: 1180, host: { params: { only: "DonutChart" } }, clock: {} });
    await app.waitFor("label:Probe donut");
    await app.drag("label:Probe donut", { x: 0, y: 0 });
    await app.wait(300);
    if (app.shows("text:/Probe x: 1,000/")) throw new Error("the hole picked a slice");
  });

  test("slices at the magnitude bound draw half and half", async () => {
    const app = await open("./charts.tsx", opts("DonutHuge"));
    await app.waitFor("text:/PROBE X/i");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/50%/");
    if (app.shows("text:inf")) throw new Error("an overflowed total");
  });

  test("slices past the magnitude bound show the error, not slices", async () => {
    const app = await open("./charts.tsx", opts("DonutOver"));
    await app.waitFor("text:/PROBE DONUT/i");
    if (app.shows("text:/PROBE X/i")) throw new Error("drew slices past the bound");
  });
});
