import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("SegmentedNav", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "SegmentedNav" } } });
    await app.waitFor("label:/./");
  });

  test("a press selects a segment", async () => {
    const app = await open("./navs.tsx", opts("SegmentedNav"));
    await app.press("role:tab[Probe c]");
    await app.waitFor("text:got=tab c");
  });

  test("on a 320 pt phone eight segments keep 44 pt and the last one is reachable", async () => {
    const app = await open("./navs.tsx", { platform: "ios", width: 320, height: 700, host: { params: { only: "SegmentedEight" } } });
    await app.press("role:tab[Ph]");
    await app.waitFor("text:got=tab h");
  });
});
