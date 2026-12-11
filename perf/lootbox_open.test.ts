import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2152 LootboxOpen: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2152" } });
  await measure(app, "2152 LootboxOpen mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2152 LOOTBOXOPEN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
