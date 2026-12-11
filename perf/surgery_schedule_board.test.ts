import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0872 SurgeryScheduleBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0872" } });
  await measure(app, "0872 SurgeryScheduleBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0872 SURGERYSCHEDULEBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
