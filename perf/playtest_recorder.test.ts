import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2177 PlaytestRecorder: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2177" } });
  await measure(app, "2177 PlaytestRecorder theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
