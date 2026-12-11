import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0433 EconomicCalendar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0433" } });
  await measure(app, "0433 EconomicCalendar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0433 ECONOMICCALENDAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
