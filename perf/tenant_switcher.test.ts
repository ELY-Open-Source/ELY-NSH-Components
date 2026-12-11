import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1157 TenantSwitcher: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1157" } });
  await measure(app, "1157 TenantSwitcher mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1157 TENANTSWITCHER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
