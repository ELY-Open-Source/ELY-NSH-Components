import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, host: { params: { only } } });

describe("Container", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Container" } } });
    await app.waitFor("text:Night drive session");
  });

  test("its small measure: 640 pt wide, 24 pt in from each side", async () => {
    const app = await open("./layout.tsx", opts("Container"));
    await app.waitFor("text:at=24,0,592x17");
  });

  test("centers in a row too", async () => {
    const app = await open("./layout.tsx", opts("ContainerRow"));
    await app.waitFor("text:cell=900,0,0x17");
  });
});
