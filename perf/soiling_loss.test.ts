import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2323 SoilingLoss: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2323" } });
  await measure(app, "2323 SoilingLoss mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2323 SOILINGLOSS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
