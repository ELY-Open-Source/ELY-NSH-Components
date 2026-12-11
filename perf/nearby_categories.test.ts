import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1817 NearbyCategories: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1817" } });
  await measure(app, "1817 NearbyCategories mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1817 NEARBYCATEGORIES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
