import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1277 AutomationLane: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1277" } });
  await measure(app, "1277 AutomationLane mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1277 AUTOMATIONLANE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
