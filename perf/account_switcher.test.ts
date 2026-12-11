import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0485 AccountSwitcher: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0485" } });
  await measure(app, "0485 AccountSwitcher mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0485 ACCOUNTSWITCHER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
