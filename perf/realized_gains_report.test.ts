import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0412 RealizedGainsReport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0412" } });
  await measure(app, "0412 RealizedGainsReport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0412 REALIZEDGAINSREPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
