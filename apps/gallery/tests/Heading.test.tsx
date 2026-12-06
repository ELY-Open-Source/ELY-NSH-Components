import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Heading", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Heading" } } });
    await app.waitFor("role:header[Export stems]");
  });

  test("is a header for screen readers", async () => {
    const app = await open("./display.tsx", opts("Heading"));
    await app.waitFor("role:header[Probe heading]");
  });
});
