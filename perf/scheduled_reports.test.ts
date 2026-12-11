import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1078 ScheduledReports: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1078" } });
  await measure(app, "1078 ScheduledReports mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1078 SCHEDULEDREPORTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
