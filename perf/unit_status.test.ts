import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2492 UnitStatus: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2492" } });
  await measure(app, "2492 UnitStatus theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
