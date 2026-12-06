import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Text", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Text" } } });
    await app.waitFor("text:Route each channel to its own stem before you bounce the mix.");
  });

  test("reads as its text", async () => {
    const app = await open("./display.tsx", opts("Text"));
    await app.waitFor("text:Probe body");
  });

  test("a new role takes its screen-reader role", async () => {
    const app = await open("./display.tsx", opts("TextRole"));
    await app.waitFor("role:header[Probe role]");
  });
});
