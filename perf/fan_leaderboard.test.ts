import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2046 FanLeaderboard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2046" } });
  await measure(app, "2046 FanLeaderboard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2046 FANLEADERBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
