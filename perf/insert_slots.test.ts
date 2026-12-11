import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1296 InsertSlots: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1296" } });
  await measure(app, "1296 InsertSlots mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1296 INSERTSLOTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
