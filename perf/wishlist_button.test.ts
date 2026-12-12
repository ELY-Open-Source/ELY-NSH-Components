import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0607 WishlistButton: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0607" } });
  await measure(app, "0607 WishlistButton theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
