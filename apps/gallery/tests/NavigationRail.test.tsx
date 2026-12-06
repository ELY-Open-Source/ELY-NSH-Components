import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("NavigationRail", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "NavigationRail" } } });
    await app.waitFor("label:/./");
  });

  test("a press opens a destination", async () => {
    const app = await open("./navs.tsx", opts("NavigationRail"));
    await app.press("role:link[Probe files]");
    await app.waitFor("text:got=open #files");
  });
});
