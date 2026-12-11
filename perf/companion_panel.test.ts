import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2127 CompanionPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2127" } });
  await measure(app, "2127 CompanionPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2127 COMPANIONPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
