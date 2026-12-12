import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0698 StorefrontThemeEditor: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0698" } });
  await measure(app, "0698 StorefrontThemeEditor theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
