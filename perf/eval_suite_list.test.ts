import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2588 EvalSuiteList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2588" } });
  await measure(app, "2588 EvalSuiteList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
