import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, host: { params: { only } } });

describe("Grid", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Grid" } } });
    await app.waitFor("text:Crash");
  });

  test("four columns on a desktop, two on a phone", async () => {
    const desk = await open("./layout.tsx", opts("Grid"));
    await desk.waitFor("text:cell=0,0,207x17");
    const phone = await open("./layout.tsx", { platform: "ios", width: 375, height: 815, host: { params: { only: "Grid" } } });
    await phone.waitFor("text:cell=0,0,176x17");
  });
});
