import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0281 VideoGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0281" } });
  await measure(app, "0281 VideoGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0281 VIDEOGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
