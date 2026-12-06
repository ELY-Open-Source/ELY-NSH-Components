import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } }, clock: {} });

describe("RelativeTime", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "RelativeTime" } }, clock: {} });
    await app.waitFor("text:4 min ago");
  });

  test("reads how long ago in whole units", async () => {
    const app = await open("./display.tsx", opts("RelativeTime"));
    await app.waitFor("text:2 min ago");
  });

  test("a time that is no moment shows nothing", async () => {
    const app = await open("./display.tsx", opts("RelativeTimeInvalid"));
    await app.waitFor("text:copied=0");
    await app.wait(1100);
    if (app.texts().some((t) => t === "Now")) throw new Error("NaN read as Now");
  });
});
