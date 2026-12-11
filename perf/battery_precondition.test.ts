import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1702 BatteryPrecondition: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1702" } });
  await measure(app, "1702 BatteryPrecondition mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1702 BATTERYPRECONDITION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
