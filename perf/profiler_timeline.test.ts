import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1214 ProfilerTimeline: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1214" } });
  await measure(app, "1214 ProfilerTimeline theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
