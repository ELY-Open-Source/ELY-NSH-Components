import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1251 FirewallRules: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1251" } });
  await measure(app, "1251 FirewallRules mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1251 FIREWALLRULES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
