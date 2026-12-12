import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2246 SamplingPlan: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2246" } });
  await measure(app, "2246 SamplingPlan theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
