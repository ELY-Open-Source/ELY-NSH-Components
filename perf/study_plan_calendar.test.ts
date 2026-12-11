import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1043 StudyPlanCalendar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1043" } });
  await measure(app, "1043 StudyPlanCalendar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1043 STUDYPLANCALENDAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
