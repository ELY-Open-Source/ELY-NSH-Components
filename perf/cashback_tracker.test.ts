import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0523 CashbackTracker: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0523" } });
  await measure(app, "0523 CashbackTracker theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
