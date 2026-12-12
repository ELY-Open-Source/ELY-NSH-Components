import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2430 AccessibilityToolbar: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2430" } });
  await measure(app, "2430 AccessibilityToolbar theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
