import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2554 StepRetry: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2554" } });
  await measure(app, "2554 StepRetry mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2554 STEPRETRY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
