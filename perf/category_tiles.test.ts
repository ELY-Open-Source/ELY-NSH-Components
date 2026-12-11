import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0615 CategoryTiles: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0615" } });
  await measure(app, "0615 CategoryTiles mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0615 CATEGORYTILES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
