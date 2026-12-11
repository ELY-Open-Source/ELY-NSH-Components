import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0154 CardGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0154" } });
  await measure(app, "0154 CardGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0154 CARDGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
