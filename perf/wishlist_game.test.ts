import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2160 WishlistGame: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2160" } });
  await measure(app, "2160 WishlistGame theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
