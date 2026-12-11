import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0557 RepaymentSchedule: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0557" } });
  await measure(app, "0557 RepaymentSchedule mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0557 REPAYMENTSCHEDULE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
