import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2526 CivicCalendar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2526" } });
  await measure(app, "2526 CivicCalendar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2526 CIVICCALENDAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
