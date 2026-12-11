import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2086 Scoreboard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2086" } });
  await measure(app, "2086 Scoreboard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2086 SCOREBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
