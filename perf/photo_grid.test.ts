import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1886 PhotoGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1886" } });
  await measure(app, "1886 PhotoGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1886 PHOTOGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
