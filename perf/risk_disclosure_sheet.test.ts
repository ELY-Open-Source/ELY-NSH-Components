import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0450 RiskDisclosureSheet: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0450" } });
  await measure(app, "0450 RiskDisclosureSheet mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0450 RISKDISCLOSURESHEET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
