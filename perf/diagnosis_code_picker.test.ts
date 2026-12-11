import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0861 DiagnosisCodePicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0861" } });
  await measure(app, "0861 DiagnosisCodePicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0861 DIAGNOSISCODEPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
