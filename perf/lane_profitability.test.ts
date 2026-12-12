import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0816 LaneProfitability: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0816" } });
  await measure(app, "0816 LaneProfitability theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
