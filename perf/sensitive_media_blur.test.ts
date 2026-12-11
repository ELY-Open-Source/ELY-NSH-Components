import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1947 SensitiveMediaBlur: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1947" } });
  await measure(app, "1947 SensitiveMediaBlur mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1947 SENSITIVEMEDIABLUR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
