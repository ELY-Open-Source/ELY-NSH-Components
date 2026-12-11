import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1862 PostCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1862" } });
  await measure(app, "1862 PostCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1862 POSTCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
