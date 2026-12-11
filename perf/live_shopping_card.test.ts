import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0623 LiveShoppingCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0623" } });
  await measure(app, "0623 LiveShoppingCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0623 LIVESHOPPINGCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
