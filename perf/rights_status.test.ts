import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1443 RightsStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1443" } });
  await measure(app, "1443 RightsStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1443 RIGHTSSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
