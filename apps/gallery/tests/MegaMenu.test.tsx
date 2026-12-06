import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("MegaMenu", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "MegaMenu" } } });
    await app.waitFor("label:/./");
  });

  test("a top entry opens columns of entries", async () => {
    const app = await open("./navs.tsx", opts("MegaMenu"));
    await app.press("role:button[Probe library]");
    await app.waitFor("text:PROBE DRUMS");
    await app.press("role:menuitem[Probe kick]");
    await app.waitFor("text:got=select kick");
  });
});
