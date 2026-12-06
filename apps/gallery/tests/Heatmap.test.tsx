import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("Heatmap", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Heatmap" } } });
    await app.waitFor("label:Bookings by hour");
  });

  test("the keys step through it and the readout names what is in hand", async () => {
    const app = await open("./charts.tsx", opts("Heatmap"));
    await app.waitFor("label:Probe heat");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe r1, Probe c1: 1/");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe r1, Probe c2: 2/");
  });

  test("values that do not fill the grid show why instead of a chart", async () => {
    const app = await open("./charts.tsx", opts("HeatBad"));
    await app.waitFor("text:Values do not fit 2 by 2");
  });

  test("repeated row and column names keep their own cells", async () => {
    const app = await open("./charts.tsx", opts("HeatDup"));
    await app.waitFor("label:Probe heat");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe r, Probe c: 1/");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe r, Probe c: 2/");
    await app.keyboard.press("ArrowDown");
    await app.waitFor("text:/Probe r, Probe c: 4/");
  });

  test("on a touch screen a finger picks the cell under it", async () => {
    const app = await open("./charts.tsx", { platform: "ios" as const, width: 820, height: 1180, host: { params: { only: "Heatmap" } } });
    await app.waitFor("label:Probe heat");
    await app.drag("label:Probe heat", { x: 60, y: 30 });
    await app.waitFor("text:/Probe r2, Probe c2: 4/");
  });
});
