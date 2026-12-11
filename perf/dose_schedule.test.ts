import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0895 DoseSchedule: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0895" } });
  await measure(app, "0895 DoseSchedule mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0895 DOSESCHEDULE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
