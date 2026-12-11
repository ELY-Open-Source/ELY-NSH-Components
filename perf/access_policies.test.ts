import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2630 AccessPolicies: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2630" } });
  await measure(app, "2630 AccessPolicies mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2630 ACCESSPOLICIES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
