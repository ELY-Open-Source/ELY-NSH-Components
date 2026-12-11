import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0914 SleepStagesChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0914" } });
  await measure(app, "0914 SleepStagesChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0914 SLEEPSTAGESCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
