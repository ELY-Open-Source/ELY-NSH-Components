import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("Masonry", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Masonry" } } });
    await app.waitFor("label:/./");
  });

  test("the third card goes under the shorter first column", async () => {
    const app = await open("./boards.tsx", opts("Masonry"));
    await app.waitFor("text:PROBE PACK C");
    await app.press("role:button[Probe pack c, Short]");
    await app.waitFor("text:got=press 2");
  });
});
