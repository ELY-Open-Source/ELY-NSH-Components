import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1122 GeneralSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1122" } });
  await measure(app, "1122 GeneralSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1122 GENERALSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
