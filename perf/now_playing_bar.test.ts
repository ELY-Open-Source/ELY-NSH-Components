import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1368 NowPlayingBar: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1368" } });
  await measure(app, "1368 NowPlayingBar theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
