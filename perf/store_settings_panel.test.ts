import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0702 StoreSettingsPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0702" } });
  await measure(app, "0702 StoreSettingsPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0702 STORESETTINGSPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
