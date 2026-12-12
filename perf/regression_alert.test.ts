import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2593 RegressionAlert: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2593" } });
  await measure(app, "2593 RegressionAlert theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
