import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1732 FareEstimate: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1732" } });
  await measure(app, "1732 FareEstimate theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
