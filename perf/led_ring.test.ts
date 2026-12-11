import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0323 LedRing: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0323" } });
  await measure(app, "0323 LedRing mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0323 LEDRING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
