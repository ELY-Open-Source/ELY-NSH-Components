import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0792 DriverEarnings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0792" } });
  await measure(app, "0792 DriverEarnings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0792 DRIVEREARNINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
