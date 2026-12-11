import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1782 DamageReport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1782" } });
  await measure(app, "1782 DamageReport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1782 DAMAGEREPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
