import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1356 SaturationPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1356" } });
  await measure(app, "1356 SaturationPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1356 SATURATIONPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
