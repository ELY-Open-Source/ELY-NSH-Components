import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0349 EqCurve: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0349" } });
  await measure(app, "0349 EqCurve mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0349 EQCURVE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
