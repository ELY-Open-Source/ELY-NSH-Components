import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0589 ProductCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0589" } });
  await measure(app, "0589 ProductCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0589 PRODUCTCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
