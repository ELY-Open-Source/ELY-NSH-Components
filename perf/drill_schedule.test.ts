import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2467 DrillSchedule: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2467" } });
  await measure(app, "2467 DrillSchedule mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2467 DRILLSCHEDULE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
