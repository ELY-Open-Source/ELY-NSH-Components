import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1736 DriverInfo: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1736" } });
  await measure(app, "1736 DriverInfo mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1736 DRIVERINFO");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
