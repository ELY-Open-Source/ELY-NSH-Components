import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1705 TripPlannerEnergy: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1705" } });
  await measure(app, "1705 TripPlannerEnergy mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1705 TRIPPLANNERENERGY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
