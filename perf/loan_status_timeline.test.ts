import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0561 LoanStatusTimeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0561" } });
  await measure(app, "0561 LoanStatusTimeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0561 LOANSTATUSTIMELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
