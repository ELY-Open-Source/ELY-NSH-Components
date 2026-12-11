import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2373 PnlByPortfolio: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2373" } });
  await measure(app, "2373 PnlByPortfolio mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2373 PNLBYPORTFOLIO");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
