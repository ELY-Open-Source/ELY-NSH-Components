import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1293 ChannelStrip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1293" } });
  await measure(app, "1293 ChannelStrip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1293 CHANNELSTRIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
