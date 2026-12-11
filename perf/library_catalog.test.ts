import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2514 LibraryCatalog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2514" } });
  await measure(app, "2514 LibraryCatalog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2514 LIBRARYCATALOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
