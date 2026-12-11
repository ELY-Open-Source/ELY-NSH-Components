import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0893 MedicationList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0893" } });
  await measure(app, "0893 MedicationList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0893 MEDICATIONLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
