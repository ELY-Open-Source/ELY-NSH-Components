import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2334 HydroReservoir: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2334" } });
  await measure(app, "2334 HydroReservoir mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2334 HYDRORESERVOIR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
