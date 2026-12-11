import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0869 GrowthChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0869" } });
  await measure(app, "0869 GrowthChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0869 GROWTHCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
