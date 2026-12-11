import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0746 ReorderPointCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0746" } });
  await measure(app, "0746 ReorderPointCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0746 REORDERPOINTCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
