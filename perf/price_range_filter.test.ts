import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0612 PriceRangeFilter: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0612" } });
  await measure(app, "0612 PriceRangeFilter theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
