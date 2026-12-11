import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2343 ChargeDischargePlan: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2343" } });
  await measure(app, "2343 ChargeDischargePlan mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2343 CHARGEDISCHARGEPLAN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
