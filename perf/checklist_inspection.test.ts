import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2215 ChecklistInspection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2215" } });
  await measure(app, "2215 ChecklistInspection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2215 CHECKLISTINSPECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
