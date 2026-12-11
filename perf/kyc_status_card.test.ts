import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0444 KycStatusCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0444" } });
  await measure(app, "0444 KycStatusCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0444 KYCSTATUSCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
