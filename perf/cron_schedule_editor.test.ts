import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1194 CronScheduleEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1194" } });
  await measure(app, "1194 CronScheduleEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1194 CRONSCHEDULEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
