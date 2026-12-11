import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1562 BatteryStorage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1562" } });
  await measure(app, "1562 BatteryStorage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1562 BATTERYSTORAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
