import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0405 CostBasisPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0405" } });
  await measure(app, "0405 CostBasisPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0405 COSTBASISPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
