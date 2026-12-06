import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, host: { params: { only } } });

describe("Notification", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Notification" } } });
    await app.waitFor("text:Bounce finished");
  });

  test("it is a quiet group with its time; its dismiss reports", async () => {
    const app = await open("./overlays.tsx", opts("Notification"));
    await app.waitFor("role:group[Probe note, Probe detail]");
    await app.waitFor("text:2m");
    await app.press("role:button[Dismiss]");
    await app.waitFor("text:got=dismiss");
  });
});
