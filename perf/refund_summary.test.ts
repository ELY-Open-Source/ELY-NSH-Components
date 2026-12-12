import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0654 RefundSummary: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0654" } });
  await measure(app, "0654 RefundSummary theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
