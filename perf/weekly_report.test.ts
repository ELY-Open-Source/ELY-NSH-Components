import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1038 WeeklyReport: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1038" } });
  await measure(app, "1038 WeeklyReport theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
