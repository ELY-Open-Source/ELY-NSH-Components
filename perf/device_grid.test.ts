import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1525 DeviceGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1525" } });
  await measure(app, "1525 DeviceGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1525 DEVICEGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
