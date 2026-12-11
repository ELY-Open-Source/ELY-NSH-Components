import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1775 BatteryRangeCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1775" } });
  await measure(app, "1775 BatteryRangeCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1775 BATTERYRANGECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
