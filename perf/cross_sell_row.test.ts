import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0643 CrossSellRow: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0643" } });
  await measure(app, "0643 CrossSellRow theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
