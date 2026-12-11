import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0358 SilkscreenLabel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0358" } });
  await measure(app, "0358 SilkscreenLabel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0358 SILKSCREENLABEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
