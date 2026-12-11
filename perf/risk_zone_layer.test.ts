import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2457 RiskZoneLayer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2457" } });
  await measure(app, "2457 RiskZoneLayer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2457 RISKZONELAYER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
