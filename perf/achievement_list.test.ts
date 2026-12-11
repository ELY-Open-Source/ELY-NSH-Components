import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2124 AchievementList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2124" } });
  await measure(app, "2124 AchievementList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2124 ACHIEVEMENTLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
