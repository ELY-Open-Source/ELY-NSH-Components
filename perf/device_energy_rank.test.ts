import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1560 DeviceEnergyRank: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1560" } });
  await measure(app, "1560 DeviceEnergyRank mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1560 DEVICEENERGYRANK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
