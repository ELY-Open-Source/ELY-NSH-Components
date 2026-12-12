import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1458 LensSelector: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1458" } });
  await measure(app, "1458 LensSelector theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
