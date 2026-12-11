import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0867 FluidBalanceChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0867" } });
  await measure(app, "0867 FluidBalanceChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0867 FLUIDBALANCECHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
