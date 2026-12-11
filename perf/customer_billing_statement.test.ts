import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0813 CustomerBillingStatement: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0813" } });
  await measure(app, "0813 CustomerBillingStatement mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0813 CUSTOMERBILLINGSTATEMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
