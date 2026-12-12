import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2615 ScheduleTrigger: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2615" } });
  await measure(app, "2615 ScheduleTrigger theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
