import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2160 WishlistGame: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2160" } });
  await measure(app, "2160 WishlistGame mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2160 WISHLISTGAME");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
