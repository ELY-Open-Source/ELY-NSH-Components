import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1613 IntegrationBridge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1613" } });
  await measure(app, "1613 IntegrationBridge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1613 INTEGRATIONBRIDGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
