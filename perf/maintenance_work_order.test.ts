import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2208 MaintenanceWorkOrder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2208" } });
  await measure(app, "2208 MaintenanceWorkOrder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2208 MAINTENANCEWORKORDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
