import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1577 AutomationList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1577" } });
  await measure(app, "1577 AutomationList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1577 AUTOMATIONLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
