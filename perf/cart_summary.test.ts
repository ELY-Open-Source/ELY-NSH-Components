import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0630 CartSummary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0630" } });
  await measure(app, "0630 CartSummary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0630 CARTSUMMARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
