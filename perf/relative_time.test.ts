import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0071 RelativeTime: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0071" } });
  await measure(app, "0071 RelativeTime mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0071 RELATIVETIME");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
