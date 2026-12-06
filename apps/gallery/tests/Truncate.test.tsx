import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Truncate", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Truncate" } } });
    await app.waitFor("text:Bounced the full mix at 48 kHz, 24 bit, with the kick and bass printed to separate stems for the mastering pass.");
  });

  test("screen readers read it whole", async () => {
    const app = await open("./display.tsx", opts("Truncate"));
    await app.waitFor("text:Probe truncate");
  });
});
