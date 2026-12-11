import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1603 BatteryList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1603" } });
  await measure(app, "1603 BatteryList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1603 BATTERYLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
