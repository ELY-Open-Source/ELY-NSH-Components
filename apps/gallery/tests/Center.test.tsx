import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, host: { params: { only } } });

describe("Center", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Center" } } });
    await app.waitFor("text:120 BPM");
  });

  test("centers its content both ways", async () => {
    const app = await open("./layout.tsx", opts("Center"));
    await app.waitFor("text:at=438,142,24x17");
  });
});
