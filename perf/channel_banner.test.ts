import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1978 ChannelBanner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1978" } });
  await measure(app, "1978 ChannelBanner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1978 CHANNELBANNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
