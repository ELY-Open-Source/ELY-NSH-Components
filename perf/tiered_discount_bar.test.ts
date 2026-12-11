import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0680 TieredDiscountBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0680" } });
  await measure(app, "0680 TieredDiscountBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0680 TIEREDDISCOUNTBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
