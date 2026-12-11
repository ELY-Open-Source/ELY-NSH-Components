import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1663 VideoAppGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1663" } });
  await measure(app, "1663 VideoAppGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1663 VIDEOAPPGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
