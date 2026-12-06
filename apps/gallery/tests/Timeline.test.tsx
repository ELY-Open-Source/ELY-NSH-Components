import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("Timeline", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Timeline" } } });
    await app.waitFor("label:/./");
  });

  test("each event reads as its time then what happened", async () => {
    const app = await open("./boards.tsx", opts("Timeline"));
    await app.waitFor("label:Probe history");
    await app.waitFor("label:21:04, Probe bounce");
    await app.waitFor("label:21:00, Probe record");
  });
});
