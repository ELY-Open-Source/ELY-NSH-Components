import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1034 AtRiskStudents: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1034" } });
  await measure(app, "1034 AtRiskStudents mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1034 ATRISKSTUDENTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
