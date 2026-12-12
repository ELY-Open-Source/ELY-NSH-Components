import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0956 AttendanceRoll: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0956" } });
  await measure(app, "0956 AttendanceRoll theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
