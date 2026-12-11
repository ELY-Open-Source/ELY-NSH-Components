import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0855 PatientBanner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0855" } });
  await measure(app, "0855 PatientBanner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0855 PATIENTBANNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
