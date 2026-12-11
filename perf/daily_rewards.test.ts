import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2156 DailyRewards: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2156" } });
  await measure(app, "2156 DailyRewards mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2156 DAILYREWARDS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
