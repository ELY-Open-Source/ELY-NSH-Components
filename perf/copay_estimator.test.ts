import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0827 CopayEstimator: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0827" } });
  await measure(app, "0827 CopayEstimator theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
