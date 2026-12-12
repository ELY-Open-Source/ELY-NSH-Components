import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1264 VariablesInspector: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1264" } });
  await measure(app, "1264 VariablesInspector theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
