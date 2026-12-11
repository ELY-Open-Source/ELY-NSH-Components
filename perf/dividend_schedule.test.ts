import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0406 DividendSchedule: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0406" } });
  await measure(app, "0406 DividendSchedule mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0406 DIVIDENDSCHEDULE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
