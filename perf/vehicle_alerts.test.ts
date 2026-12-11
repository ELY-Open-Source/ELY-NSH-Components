import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1728 VehicleAlerts: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1728" } });
  await measure(app, "1728 VehicleAlerts mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1728 VEHICLEALERTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
