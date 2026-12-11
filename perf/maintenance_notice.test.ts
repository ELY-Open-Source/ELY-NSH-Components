import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1152 MaintenanceNotice: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1152" } });
  await measure(app, "1152 MaintenanceNotice mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1152 MAINTENANCENOTICE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
