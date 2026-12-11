import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0681 DailyCheckIn: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0681" } });
  await measure(app, "0681 DailyCheckIn mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0681 DAILYCHECKIN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
