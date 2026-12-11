import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1816 ListsCollection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1816" } });
  await measure(app, "1816 ListsCollection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1816 LISTSCOLLECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
