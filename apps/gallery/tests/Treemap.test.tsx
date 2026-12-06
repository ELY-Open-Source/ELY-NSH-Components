import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("Treemap", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Treemap" } } });
    await app.waitFor("label:Storage by project");
  });

  test("the keys reach a tile and the readout gives its share", async () => {
    const app = await open("./charts.tsx", opts("Treemap"));
    await app.waitFor("label:Probe tiles");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/^Probe (big: 3, 75|small: 1, 25)/");
  });

  test("on a touch screen a finger picks the tile under it", async () => {
    const app = await open("./charts.tsx", { platform: "ios" as const, width: 820, height: 1180, host: { params: { only: "Treemap" } } });
    await app.waitFor("label:Probe tiles");
    await app.drag("label:Probe tiles", { x: 0, y: 0 });
    await app.waitFor("text:/^Probe big: 3, 75/");
  });

  test("a value below zero shows why", async () => {
    const app = await open("./charts.tsx", opts("TreemapBad"));
    await app.waitFor("text:Negative value in Probe neg");
  });
});
