import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1078 ScheduledReports: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1078" } });
  await measure(app, "1078 ScheduledReports theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
