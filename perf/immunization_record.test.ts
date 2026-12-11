import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0823 ImmunizationRecord: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0823" } });
  await measure(app, "0823 ImmunizationRecord mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0823 IMMUNIZATIONRECORD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
