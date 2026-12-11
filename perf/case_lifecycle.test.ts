import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2438 CaseLifecycle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2438" } });
  await measure(app, "2438 CaseLifecycle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2438 CASELIFECYCLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
