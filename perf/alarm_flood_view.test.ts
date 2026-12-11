import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2266 AlarmFloodView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2266" } });
  await measure(app, "2266 AlarmFloodView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2266 ALARMFLOODVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
