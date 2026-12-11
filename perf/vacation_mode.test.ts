import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1591 VacationMode: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1591" } });
  await measure(app, "1591 VacationMode mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1591 VACATIONMODE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
