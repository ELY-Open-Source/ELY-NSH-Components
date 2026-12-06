import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, storage: { only } });

describe("TabBar", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "TabBar" } });
    await app.waitFor("label:/./");
  });

  test("a press opens a destination", async () => {
    const app = await open("./navs.tsx", opts("TabBar"));
    await app.press("role:link[Probe arrange]");
    await app.waitFor("text:got=open #edit");
  });
});
