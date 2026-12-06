import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, host: { params: { only } } });

describe("NotificationCenter", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "NotificationCenter" } } });
    await app.waitFor("text:Notifications");
  });

  test("an entry dismisses by its place; Clear all empties it", async () => {
    const app = await open("./overlays.tsx", opts("NotificationCenter"));
    await app.waitFor("text:Probe two");
    await app.press("role:group[Probe two, Probe body two] >> role:button[Dismiss]");
    await app.waitFor("text:got=dismiss 1");
    await app.press("role:button[Clear all]");
    await app.waitFor("text:No notifications");
  });
});
