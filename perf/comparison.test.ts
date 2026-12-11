import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0158 Comparison: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0158" } });
  await measure(app, "0158 Comparison mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0158 COMPARISON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
