import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1450 WhiteBalanceSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1450" } });
  await measure(app, "1450 WhiteBalanceSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1450 WHITEBALANCESELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
