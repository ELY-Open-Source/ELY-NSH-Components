import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1709 EfficiencyTips: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1709" } });
  await measure(app, "1709 EfficiencyTips mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1709 EFFICIENCYTIPS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
