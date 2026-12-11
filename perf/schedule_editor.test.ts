import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1581 ScheduleEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1581" } });
  await measure(app, "1581 ScheduleEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1581 SCHEDULEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
