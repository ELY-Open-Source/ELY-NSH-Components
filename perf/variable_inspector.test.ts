import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2611 VariableInspector: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2611" } });
  await measure(app, "2611 VariableInspector theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
