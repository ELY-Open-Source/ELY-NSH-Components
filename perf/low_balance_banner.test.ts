import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0488 LowBalanceBanner: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0488" } });
  await measure(app, "0488 LowBalanceBanner theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
