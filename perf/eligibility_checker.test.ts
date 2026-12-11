import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2417 EligibilityChecker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2417" } });
  await measure(app, "2417 EligibilityChecker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2417 ELIGIBILITYCHECKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
