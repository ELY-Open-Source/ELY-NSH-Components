import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2078 ObjectiveTracker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2078" } });
  await measure(app, "2078 ObjectiveTracker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2078 OBJECTIVETRACKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
