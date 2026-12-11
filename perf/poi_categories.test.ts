import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1644 PoiCategories: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1644" } });
  await measure(app, "1644 PoiCategories mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1644 POICATEGORIES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
