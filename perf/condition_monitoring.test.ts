import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2212 ConditionMonitoring: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2212" } });
  await measure(app, "2212 ConditionMonitoring mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2212 CONDITIONMONITORING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
