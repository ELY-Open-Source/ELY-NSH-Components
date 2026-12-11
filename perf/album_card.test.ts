import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1372 AlbumCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1372" } });
  await measure(app, "1372 AlbumCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1372 ALBUMCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
