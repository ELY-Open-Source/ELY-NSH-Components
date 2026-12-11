import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0556 CreditReportSummary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0556" } });
  await measure(app, "0556 CreditReportSummary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0556 CREDITREPORTSUMMARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
