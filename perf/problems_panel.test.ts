import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1257 ProblemsPanel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1257" } });
  await measure(app, "1257 ProblemsPanel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
