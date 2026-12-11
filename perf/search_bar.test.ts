import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0131 SearchBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0131" } });
  await measure(app, "0131 SearchBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0131 SEARCHBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
