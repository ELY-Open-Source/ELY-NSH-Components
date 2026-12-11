import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0420 EarningsCalendar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0420" } });
  await measure(app, "0420 EarningsCalendar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0420 EARNINGSCALENDAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
