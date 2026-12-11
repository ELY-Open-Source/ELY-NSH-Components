import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2209 PreventiveSchedule: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2209" } });
  await measure(app, "2209 PreventiveSchedule mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2209 PREVENTIVESCHEDULE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
