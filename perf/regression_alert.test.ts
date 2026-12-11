import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2593 RegressionAlert: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2593" } });
  await measure(app, "2593 RegressionAlert mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2593 REGRESSIONALERT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
