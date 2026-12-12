import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0295 LargeTitleHeader: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0295" } });
  await measure(app, "0295 LargeTitleHeader theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
