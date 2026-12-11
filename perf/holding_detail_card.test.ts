import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0404 HoldingDetailCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0404" } });
  await measure(app, "0404 HoldingDetailCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0404 HOLDINGDETAILCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
