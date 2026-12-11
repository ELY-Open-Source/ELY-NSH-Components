import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1788 FareCalendar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1788" } });
  await measure(app, "1788 FareCalendar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1788 FARECALENDAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
