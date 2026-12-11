import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0562 CollateralForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0562" } });
  await measure(app, "0562 CollateralForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0562 COLLATERALFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
