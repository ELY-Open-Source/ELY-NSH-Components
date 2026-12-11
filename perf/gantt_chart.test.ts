import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0162 GanttChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0162" } });
  await measure(app, "0162 GanttChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0162 GANTTCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
