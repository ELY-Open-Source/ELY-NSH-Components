import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0419 FinancialStatements: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0419" } });
  await measure(app, "0419 FinancialStatements mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0419 FINANCIALSTATEMENTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
