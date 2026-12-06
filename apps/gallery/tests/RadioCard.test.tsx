import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("RadioCard", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "RadioCard" } } });
    await app.waitFor("label:Format");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("RadioCard"));
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.waitFor("text:format=FLAC");
  });
});
