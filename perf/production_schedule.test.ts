import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2223 ProductionSchedule: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2223" } });
  await measure(app, "2223 ProductionSchedule mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2223 PRODUCTIONSCHEDULE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
