import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2261 AlarmList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2261" } });
  await measure(app, "2261 AlarmList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2261 ALARMLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
