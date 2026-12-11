import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1588 AutomationLog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1588" } });
  await measure(app, "1588 AutomationLog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1588 AUTOMATIONLOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
