import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0413 MultiAccountSwitcher: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0413" } });
  await measure(app, "0413 MultiAccountSwitcher mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0413 MULTIACCOUNTSWITCHER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
