import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0381 QuickTradeBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0381" } });
  await measure(app, "0381 QuickTradeBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0381 QUICKTRADEBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
