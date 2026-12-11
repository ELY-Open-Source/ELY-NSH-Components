import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1257 ProblemsPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1257" } });
  await measure(app, "1257 ProblemsPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1257 PROBLEMSPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
