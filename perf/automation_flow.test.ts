import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1587 AutomationFlow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1587" } });
  await measure(app, "1587 AutomationFlow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1587 AUTOMATIONFLOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
