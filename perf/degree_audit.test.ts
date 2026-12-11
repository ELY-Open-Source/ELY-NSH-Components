import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1015 DegreeAudit: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1015" } });
  await measure(app, "1015 DegreeAudit mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1015 DEGREEAUDIT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
