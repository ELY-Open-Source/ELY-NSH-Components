import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1717 MaintenanceSchedule: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1717" } });
  await measure(app, "1717 MaintenanceSchedule mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1717 MAINTENANCESCHEDULE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
