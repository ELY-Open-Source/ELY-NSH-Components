import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2375 SmartMeterCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2375" } });
  await measure(app, "2375 SmartMeterCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2375 SMARTMETERCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
