import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("LineChart", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "LineChart" } } });
    await app.waitFor("label:Plays per day");
  });

  test("the keys step through the categories and the readout names the row", async () => {
    const app = await open("./charts.tsx", opts("LineChart"));
    await app.waitFor("label:Probe line");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe a: Probe s: 3, Probe t: −2/");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe b: Probe s: 1,820, Probe t: 4/");
  });

  test("a series of another length shows why instead of a chart", async () => {
    const app = await open("./charts.tsx", opts("LineBad"));
    await app.waitFor("text:Series Probe s length 1, expected 2");
  });

  test("new values move in place: the keys keep their row and go on from it", async () => {
    const app = await open("./charts.tsx", opts("LineLive"));
    await app.waitFor("label:Probe line");
    await app.keyboard.press("Tab");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe a: Probe s: 3,/");
    await app.waitFor("text:/Probe a: Probe s: 4,/");
    await app.keyboard.press("ArrowRight");
    await app.waitFor("text:/Probe b: Probe s: 1,821/");
  });

  test("on a touch screen a finger picks the row under it", async () => {
    const app = await open("./charts.tsx", { platform: "ios" as const, width: 820, height: 1180, host: { params: { only: "LineChart" } } });
    await app.waitFor("label:Probe line");
    await app.drag("label:Probe line", { x: 120, y: 0 });
    await app.waitFor("text:/Probe b: Probe s: 1,820/");
  });

  test("rows that shrink away let go of the one in hand", async () => {
    const app = await open("./charts.tsx", opts("LineShrink"));
    await app.waitFor("label:Probe line");
    await app.keyboard.press("Tab");
    await app.keyboard.press("End");
    await app.waitFor("text:/Probe c3/");
    await app.waitUntil(() => !app.shows("text:/Probe c3/"));
    if (app.shows("text:/^: /")) throw new Error("an empty readout");
  });

  test("emptied rows let go of the one in hand; new rows start with none", async () => {
    const app = await open("./charts.tsx", opts("LineEmpty"));
    await app.waitFor("label:Probe line");
    await app.keyboard.press("Tab");
    await app.keyboard.press("End");
    await app.waitFor("text:/Probe c3/");
    await app.waitFor("text:No data");
    if (app.shows("text:/^: /")) throw new Error("an empty readout beside No data");
    await app.waitFor("text:/PROBE F/i");
    if (app.shows("text:/Probe f: /")) throw new Error("a reading nobody asked for");
  });
});
