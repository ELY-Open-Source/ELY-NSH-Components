import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0838 DepartmentGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0838" } });
  await measure(app, "0838 DepartmentGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0838 DEPARTMENTGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
