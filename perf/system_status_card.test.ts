import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1073 SystemStatusCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1073" } });
  await measure(app, "1073 SystemStatusCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1073 SYSTEMSTATUSCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
