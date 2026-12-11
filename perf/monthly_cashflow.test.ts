import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0481 MonthlyCashflow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0481" } });
  await measure(app, "0481 MonthlyCashflow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0481 MONTHLYCASHFLOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
