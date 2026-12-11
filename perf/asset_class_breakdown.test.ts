import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0408 AssetClassBreakdown: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0408" } });
  await measure(app, "0408 AssetClassBreakdown mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0408 ASSETCLASSBREAKDOWN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
