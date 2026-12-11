import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2588 EvalSuiteList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2588" } });
  await measure(app, "2588 EvalSuiteList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2588 EVALSUITELIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
