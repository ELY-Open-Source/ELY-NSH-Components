import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0910 SideEffectReport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0910" } });
  await measure(app, "0910 SideEffectReport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0910 SIDEEFFECTREPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
