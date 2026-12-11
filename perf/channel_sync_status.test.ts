import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0699 ChannelSyncStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0699" } });
  await measure(app, "0699 ChannelSyncStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0699 CHANNELSYNCSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
