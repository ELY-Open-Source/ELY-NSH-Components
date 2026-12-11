import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0531 MerchantLogoRow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0531" } });
  await measure(app, "0531 MerchantLogoRow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0531 MERCHANTLOGOROW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
