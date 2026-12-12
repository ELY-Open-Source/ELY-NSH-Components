import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2594 LatencyHistogram: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2594" } });
  await measure(app, "2594 LatencyHistogram theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
