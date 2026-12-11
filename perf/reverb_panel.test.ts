import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1350 ReverbPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1350" } });
  await measure(app, "1350 ReverbPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1350 REVERBPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
