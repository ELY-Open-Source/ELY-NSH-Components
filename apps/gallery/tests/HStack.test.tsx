import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, storage: { only } });

describe("HStack", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "HStack" } });
    await app.waitFor("text:Record");
  });

  test("a row one 24 pt gap apart", async () => {
    const app = await open("./layout.tsx", opts("HStack"));
    await app.waitFor("text:at=48,0,24x17");
  });
});
