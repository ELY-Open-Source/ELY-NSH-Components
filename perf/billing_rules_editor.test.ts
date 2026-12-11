import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0812 BillingRulesEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0812" } });
  await measure(app, "0812 BillingRulesEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0812 BILLINGRULESEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
