import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1456 BatteryMediaStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1456" } });
  await measure(app, "1456 BatteryMediaStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1456 BATTERYMEDIASTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
