import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0538 UtilityBillCard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0538" } });
  await measure(app, "0538 UtilityBillCard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
