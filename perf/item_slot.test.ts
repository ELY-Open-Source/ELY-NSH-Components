import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2110 ItemSlot: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2110" } });
  await measure(app, "2110 ItemSlot mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2110 ITEMSLOT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
