import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0752 SafetyStockConfig: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0752" } });
  await measure(app, "0752 SafetyStockConfig mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0752 SAFETYSTOCKCONFIG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
