import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0794 VehicleInspection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0794" } });
  await measure(app, "0794 VehicleInspection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0794 VEHICLEINSPECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
