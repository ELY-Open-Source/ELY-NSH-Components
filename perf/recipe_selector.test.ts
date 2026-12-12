import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2203 RecipeSelector: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2203" } });
  await measure(app, "2203 RecipeSelector theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
