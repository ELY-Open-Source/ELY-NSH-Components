import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2386 RebatesFinder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2386" } });
  await measure(app, "2386 RebatesFinder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2386 REBATESFINDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
