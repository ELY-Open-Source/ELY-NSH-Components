import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0673 GroupBuyCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0673" } });
  await measure(app, "0673 GroupBuyCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0673 GROUPBUYCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
