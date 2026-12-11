import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0928 HealthTrendsDashboard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0928" } });
  await measure(app, "0928 HealthTrendsDashboard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0928 HEALTHTRENDSDASHBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
