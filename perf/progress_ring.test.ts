import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0078 ProgressRing: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0078" } });
  await measure(app, "0078 ProgressRing mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0078 PROGRESSRING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
