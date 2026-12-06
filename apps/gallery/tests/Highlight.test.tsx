import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Highlight", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Highlight" } } });
    await app.waitFor("label:Mute the kick, then solo the kick bus");
  });

  test("the marked runs read as one text", async () => {
    const app = await open("./display.tsx", opts("Highlight"));
    await app.waitFor("label:Mute the kick, then the kick bus");
    await app.waitFor("text:Mute the kick, then the kick bus");
  });
});
