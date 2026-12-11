import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2194 TrendRecorder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2194" } });
  await measure(app, "2194 TrendRecorder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2194 TRENDRECORDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
