import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1358 PhaserPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1358" } });
  await measure(app, "1358 PhaserPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1358 PHASERPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
