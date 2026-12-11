import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1391 Playhead: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1391" } });
  await measure(app, "1391 Playhead mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1391 PLAYHEAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
