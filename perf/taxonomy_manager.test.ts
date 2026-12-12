import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2065 TaxonomyManager: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2065" } });
  await measure(app, "2065 TaxonomyManager theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
