import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0362 WatchlistTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0362" } });
  await measure(app, "0362 WatchlistTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0362 WATCHLISTTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
