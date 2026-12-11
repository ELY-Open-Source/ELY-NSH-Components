import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1040 CohortCompare: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1040" } });
  await measure(app, "1040 CohortCompare mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1040 COHORTCOMPARE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
