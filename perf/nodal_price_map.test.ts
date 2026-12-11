import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2362 NodalPriceMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2362" } });
  await measure(app, "2362 NodalPriceMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2362 NODALPRICEMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
