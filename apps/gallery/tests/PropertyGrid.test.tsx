import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("PropertyGrid", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "PropertyGrid" } } });
    await app.waitFor("label:/./");
  });

  test("each editor is named by its term and reports its property", async () => {
    const app = await open("./boards.tsx", opts("PropertyGrid"));
    await app.waitFor("text:PROBE MUTE");
    await app.press("role:switch[Probe mute]");
    await app.waitFor("text:got=change Probe mute true");
  });

  test("the text editor is named by its term and typing reports the text", async () => {
    const app = await open("./boards.tsx", opts("PropertyGrid"));
    await app.waitFor("text:PROBE NAME");
    await app.type("label:Probe name", "s");
    await app.waitFor("text:got=change Probe name Kicks");
  });
});
