import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1826 DayPlan: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1826" } });
  await measure(app, "1826 DayPlan mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1826 DAYPLAN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
