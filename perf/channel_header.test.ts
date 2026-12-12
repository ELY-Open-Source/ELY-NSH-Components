import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1904 ChannelHeader: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1904" } });
  await measure(app, "1904 ChannelHeader theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
