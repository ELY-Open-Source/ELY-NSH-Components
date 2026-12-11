import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2177 PlaytestRecorder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2177" } });
  await measure(app, "2177 PlaytestRecorder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2177 PLAYTESTRECORDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
