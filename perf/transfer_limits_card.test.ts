import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0508 TransferLimitsCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0508" } });
  await measure(app, "0508 TransferLimitsCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0508 TRANSFERLIMITSCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
