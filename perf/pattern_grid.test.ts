import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0334 PatternGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0334" } });
  await measure(app, "0334 PatternGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0334 PATTERNGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
