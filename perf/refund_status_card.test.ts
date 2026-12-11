import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0542 RefundStatusCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0542" } });
  await measure(app, "0542 RefundStatusCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0542 REFUNDSTATUSCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
