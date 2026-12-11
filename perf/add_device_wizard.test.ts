import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1596 AddDeviceWizard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1596" } });
  await measure(app, "1596 AddDeviceWizard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1596 ADDDEVICEWIZARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
