import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0690 PriceRuleEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0690" } });
  await measure(app, "0690 PriceRuleEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0690 PRICERULEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
