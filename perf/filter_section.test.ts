import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1313 FilterSection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1313" } });
  await measure(app, "1313 FilterSection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1313 FILTERSECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
