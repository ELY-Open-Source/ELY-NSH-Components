import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2621 WorkflowAnalytics: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2621" } });
  await measure(app, "2621 WorkflowAnalytics theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
