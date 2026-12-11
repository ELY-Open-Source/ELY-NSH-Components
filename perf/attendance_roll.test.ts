import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0956 AttendanceRoll: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0956" } });
  await measure(app, "0956 AttendanceRoll mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0956 ATTENDANCEROLL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
