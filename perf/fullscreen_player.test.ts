import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1369 FullscreenPlayer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1369" } });
  await measure(app, "1369 FullscreenPlayer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1369 FULLSCREENPLAYER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
