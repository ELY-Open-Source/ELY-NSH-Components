import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1918 SlowModeIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1918" } });
  await measure(app, "1918 SlowModeIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1918 SLOWMODEINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
