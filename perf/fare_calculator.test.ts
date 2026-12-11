import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1755 FareCalculator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1755" } });
  await measure(app, "1755 FareCalculator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1755 FARECALCULATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
