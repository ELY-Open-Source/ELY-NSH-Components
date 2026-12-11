import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1628 DriveModeIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1628" } });
  await measure(app, "1628 DriveModeIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1628 DRIVEMODEINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
