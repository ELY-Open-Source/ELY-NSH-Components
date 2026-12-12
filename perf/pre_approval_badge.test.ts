import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0567 PreApprovalBadge: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0567" } });
  await measure(app, "0567 PreApprovalBadge theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
