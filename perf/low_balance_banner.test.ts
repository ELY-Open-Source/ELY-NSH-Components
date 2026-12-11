import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0488 LowBalanceBanner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0488" } });
  await measure(app, "0488 LowBalanceBanner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0488 LOWBALANCEBANNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
