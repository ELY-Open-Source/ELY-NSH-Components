import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2264 AlarmPriorityBadge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2264" } });
  await measure(app, "2264 AlarmPriorityBadge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2264 ALARMPRIORITYBADGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
