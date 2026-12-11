import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1683 DriveModeSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1683" } });
  await measure(app, "1683 DriveModeSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1683 DRIVEMODESELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
