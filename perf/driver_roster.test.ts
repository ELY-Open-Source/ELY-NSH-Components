import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0766 DriverRoster: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0766" } });
  await measure(app, "0766 DriverRoster mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0766 DRIVERROSTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
