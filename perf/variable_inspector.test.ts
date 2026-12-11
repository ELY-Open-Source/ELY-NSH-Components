import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2611 VariableInspector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2611" } });
  await measure(app, "2611 VariableInspector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2611 VARIABLEINSPECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
