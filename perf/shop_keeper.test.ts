import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2126 ShopKeeper: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2126" } });
  await measure(app, "2126 ShopKeeper mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2126 SHOPKEEPER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
