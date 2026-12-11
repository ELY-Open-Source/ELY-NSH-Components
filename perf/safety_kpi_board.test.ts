import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2275 SafetyKpiBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2275" } });
  await measure(app, "2275 SafetyKpiBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2275 SAFETYKPIBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
