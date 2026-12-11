import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1007 TimetableGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1007" } });
  await measure(app, "1007 TimetableGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1007 TIMETABLEGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
