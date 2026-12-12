import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2373 PnlByPortfolio: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2373" } });
  await measure(app, "2373 PnlByPortfolio theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
