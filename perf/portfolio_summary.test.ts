import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0399 PortfolioSummary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0399" } });
  await measure(app, "0399 PortfolioSummary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0399 PORTFOLIOSUMMARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
