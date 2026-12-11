import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0901 DosageCalculator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0901" } });
  await measure(app, "0901 DosageCalculator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0901 DOSAGECALCULATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
