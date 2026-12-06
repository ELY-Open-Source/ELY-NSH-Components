import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, host: { params: { only } } });

describe("VStack", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "VStack" } } });
    await app.waitFor("text:Night drive");
  });

  test("a column one 24 pt gap apart", async () => {
    const app = await open("./layout.tsx", opts("VStack"));
    await app.waitFor("text:at=0,41,900x17");
  });
});
