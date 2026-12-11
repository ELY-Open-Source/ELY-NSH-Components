import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0475 BalanceHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0475" } });
  await measure(app, "0475 BalanceHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0475 BALANCEHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
