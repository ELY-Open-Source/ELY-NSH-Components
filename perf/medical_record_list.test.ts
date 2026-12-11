import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0820 MedicalRecordList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0820" } });
  await measure(app, "0820 MedicalRecordList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0820 MEDICALRECORDLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
