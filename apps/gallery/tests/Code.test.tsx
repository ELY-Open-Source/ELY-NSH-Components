import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Code", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Code" } } });
    await app.waitFor("text:bounce --stems");
  });

  test("reads as its token", async () => {
    const app = await open("./display.tsx", opts("Code"));
    await app.waitFor("text:probe --code");
  });
});
