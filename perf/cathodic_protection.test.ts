import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2409 CathodicProtection: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2409" } });
  await measure(app, "2409 CathodicProtection theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
