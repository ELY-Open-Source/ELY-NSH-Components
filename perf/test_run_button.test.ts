import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1589 TestRunButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1589" } });
  await measure(app, "1589 TestRunButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1589 TESTRUNBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
