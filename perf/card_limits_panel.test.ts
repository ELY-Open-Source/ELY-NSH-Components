import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0516 CardLimitsPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0516" } });
  await measure(app, "0516 CardLimitsPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0516 CARDLIMITSPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
