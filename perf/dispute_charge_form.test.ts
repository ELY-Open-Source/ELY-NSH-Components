import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0530 DisputeChargeForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0530" } });
  await measure(app, "0530 DisputeChargeForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0530 DISPUTECHARGEFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
