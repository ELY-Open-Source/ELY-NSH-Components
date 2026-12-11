import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1126 IntegrationCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1126" } });
  await measure(app, "1126 IntegrationCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1126 INTEGRATIONCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
