import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1184 TestResultsTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1184" } });
  await measure(app, "1184 TestResultsTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1184 TESTRESULTSTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
