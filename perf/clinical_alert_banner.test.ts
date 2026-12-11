import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0862 ClinicalAlertBanner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0862" } });
  await measure(app, "0862 ClinicalAlertBanner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0862 CLINICALALERTBANNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
