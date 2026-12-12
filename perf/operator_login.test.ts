import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2229 OperatorLogin: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2229" } });
  await measure(app, "2229 OperatorLogin theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
