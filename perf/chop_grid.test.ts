import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1338 ChopGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1338" } });
  await measure(app, "1338 ChopGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1338 CHOPGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
