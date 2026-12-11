import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0817 PatientHomeHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0817" } });
  await measure(app, "0817 PatientHomeHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0817 PATIENTHOMEHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
