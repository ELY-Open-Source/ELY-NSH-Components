import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0376 FxRateBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0376" } });
  await measure(app, "0376 FxRateBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0376 FXRATEBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
