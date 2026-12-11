import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1744 ScheduledRide: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1744" } });
  await measure(app, "1744 ScheduledRide mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1744 SCHEDULEDRIDE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
