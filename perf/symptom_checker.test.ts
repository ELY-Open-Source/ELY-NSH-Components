import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0831 SymptomChecker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0831" } });
  await measure(app, "0831 SymptomChecker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0831 SYMPTOMCHECKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
