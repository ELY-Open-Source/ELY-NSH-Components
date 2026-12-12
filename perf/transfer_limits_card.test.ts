import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0508 TransferLimitsCard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0508" } });
  await measure(app, "0508 TransferLimitsCard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
