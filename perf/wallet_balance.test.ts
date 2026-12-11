import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2051 WalletBalance: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2051" } });
  await measure(app, "2051 WalletBalance mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2051 WALLETBALANCE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
