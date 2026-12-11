import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0262 FormulaInput: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0262" } });
  await measure(app, "0262 FormulaInput mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0262 FORMULAINPUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
