import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0907 ControlledSubstanceLog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0907" } });
  await measure(app, "0907 ControlledSubstanceLog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0907 CONTROLLEDSUBSTANCELOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
