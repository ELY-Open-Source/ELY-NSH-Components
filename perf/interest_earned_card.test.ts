import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0487 InterestEarnedCard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0487" } });
  await measure(app, "0487 InterestEarnedCard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
