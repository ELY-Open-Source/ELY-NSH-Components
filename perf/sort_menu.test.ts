import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0134 SortMenu: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0134" } });
  await measure(app, "0134 SortMenu mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0134 SORTMENU");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
