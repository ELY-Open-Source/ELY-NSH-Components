import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0642 OutOfStockNotice: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0642" } });
  await measure(app, "0642 OutOfStockNotice mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0642 OUTOFSTOCKNOTICE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
