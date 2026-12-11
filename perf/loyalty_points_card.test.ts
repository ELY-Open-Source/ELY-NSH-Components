import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0669 LoyaltyPointsCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0669" } });
  await measure(app, "0669 LoyaltyPointsCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0669 LOYALTYPOINTSCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
