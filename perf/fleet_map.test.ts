import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0764 FleetMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0764" } });
  await measure(app, "0764 FleetMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0764 FLEETMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
