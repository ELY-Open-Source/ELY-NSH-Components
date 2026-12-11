import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1701 BatteryHealth: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1701" } });
  await measure(app, "1701 BatteryHealth mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1701 BATTERYHEALTH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
