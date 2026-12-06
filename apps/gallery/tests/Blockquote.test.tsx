import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Blockquote", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Blockquote" } } });
    await app.waitFor("text:Keep the low end mono below 120 Hz and the mix will hold up on every speaker.");
  });

  test("reads as its words", async () => {
    const app = await open("./display.tsx", opts("Blockquote"));
    await app.waitFor("text:Probe quote");
  });
});
