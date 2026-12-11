import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2021 ContentCalendar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2021" } });
  await measure(app, "2021 ContentCalendar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2021 CONTENTCALENDAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
