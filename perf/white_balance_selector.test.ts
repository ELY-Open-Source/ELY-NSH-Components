import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1450 WhiteBalanceSelector: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1450" } });
  await measure(app, "1450 WhiteBalanceSelector theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
