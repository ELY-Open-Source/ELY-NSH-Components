import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2075 Crosshair: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2075" } });
  await measure(app, "2075 Crosshair mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2075 CROSSHAIR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
