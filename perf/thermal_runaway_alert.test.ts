import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2345 ThermalRunawayAlert: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2345" } });
  await measure(app, "2345 ThermalRunawayAlert mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2345 THERMALRUNAWAYALERT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
