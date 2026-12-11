import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0925 DeviceSyncStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0925" } });
  await measure(app, "0925 DeviceSyncStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0925 DEVICESYNCSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
