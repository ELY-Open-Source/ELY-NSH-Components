import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0834 PatientMessaging: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0834" } });
  await measure(app, "0834 PatientMessaging mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0834 PATIENTMESSAGING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
