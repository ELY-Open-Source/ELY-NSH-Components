import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0528 WalletProvisioning: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0528" } });
  await measure(app, "0528 WalletProvisioning mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0528 WALLETPROVISIONING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
