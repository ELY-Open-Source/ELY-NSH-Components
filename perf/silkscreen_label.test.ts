import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0358 SilkscreenLabel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0358" } });
  await measure(app, "0358 SilkscreenLabel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
