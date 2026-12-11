import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0526 InstallmentPlanPicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0526" } });
  await measure(app, "0526 InstallmentPlanPicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0526 INSTALLMENTPLANPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
