import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, host: { params: { only } } });

describe("Stack", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Stack" } } });
    await app.waitFor("text:Night drive");
  });

  test("its row look at the small 12 pt gap", async () => {
    const app = await open("./layout.tsx", opts("Stack"));
    await app.waitFor("text:at=36,0,24x17");
  });
});
