import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1867 RepostCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1867" } });
  await measure(app, "1867 RepostCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1867 REPOSTCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
