import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("NumberDisplay", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "NumberDisplay" } } });
    await app.waitFor("label:Total samples 2116800 smp");
  });

  test("groups thousands and says name, number and unit", async () => {
    const app = await open("./display.tsx", opts("NumberDisplay"));
    await app.waitFor("label:Total 1234567.5 smp");
    await app.waitFor("text:1,234,567.5");
  });
});
