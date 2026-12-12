import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1247 CostExplorer: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1247" } });
  await measure(app, "1247 CostExplorer theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
