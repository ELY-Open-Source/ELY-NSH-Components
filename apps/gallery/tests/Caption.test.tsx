import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Caption", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Caption" } } });
    await app.waitFor("text:Locked to the master clock");
  });

  test("reads as its words", async () => {
    const app = await open("./display.tsx", opts("Caption"));
    await app.waitFor("text:Probe caption");
  });
});
