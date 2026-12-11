import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0980 ProctoringStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0980" } });
  await measure(app, "0980 ProctoringStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0980 PROCTORINGSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
