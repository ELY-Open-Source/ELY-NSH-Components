import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1720 DriverProfiles: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1720" } });
  await measure(app, "1720 DriverProfiles mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1720 DRIVERPROFILES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
