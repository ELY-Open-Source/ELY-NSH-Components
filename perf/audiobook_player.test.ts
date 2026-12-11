import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2005 AudiobookPlayer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2005" } });
  await measure(app, "2005 AudiobookPlayer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2005 AUDIOBOOKPLAYER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
