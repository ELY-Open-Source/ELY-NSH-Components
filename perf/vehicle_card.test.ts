import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0765 VehicleCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0765" } });
  await measure(app, "0765 VehicleCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0765 VEHICLECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
