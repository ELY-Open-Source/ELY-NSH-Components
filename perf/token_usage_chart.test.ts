import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2595 TokenUsageChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2595" } });
  await measure(app, "2595 TokenUsageChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2595 TOKENUSAGECHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
