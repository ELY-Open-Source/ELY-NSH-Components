import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1904 ChannelHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1904" } });
  await measure(app, "1904 ChannelHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1904 CHANNELHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
