import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1882 ProfileStats: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1882" } });
  await measure(app, "1882 ProfileStats mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1882 PROFILESTATS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
