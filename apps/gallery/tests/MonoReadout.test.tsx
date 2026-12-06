import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("MonoReadout", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "MonoReadout" } } });
    await app.waitFor("label:Tempo 96.5 BPM");
  });

  test("pads with zeros and says name, number and unit", async () => {
    const app = await open("./display.tsx", opts("MonoReadout"));
    await app.waitFor("label:Tempo 96.5 BPM");
    await app.waitFor("text:096.5");
  });
});
