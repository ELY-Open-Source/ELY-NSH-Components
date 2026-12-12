import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0394 FeeEstimator: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0394" } });
  await measure(app, "0394 FeeEstimator theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
