import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0540 PayoutSchedule: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0540" } });
  await measure(app, "0540 PayoutSchedule mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0540 PAYOUTSCHEDULE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
