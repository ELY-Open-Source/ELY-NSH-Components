import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("StatCard", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "StatCard" } } });
    await app.waitFor("label:/./");
  });

  test("a metric reads as its name, figure and direction of change", async () => {
    const app = await open("./reports.tsx", opts("StatCard"));
    await app.waitFor("label:/^Probe plays, 1,204, .*-12/");
    await app.waitFor("label:Probe peak, -3.1 dB");
  });

  test("a change of zero is dimmed and not read as a rise or a fall", async () => {
    const app = await open("./reports.tsx", opts("StatCard"));
    await app.waitFor("label:/^Probe still, 40, .*0%/");
    if (app.shows("label:/^Probe still, 40, (Up|Down) /")) throw new Error("zero read as a direction");
  });
});
