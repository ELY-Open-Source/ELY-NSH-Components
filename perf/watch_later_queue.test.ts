import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1988 WatchLaterQueue: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1988" } });
  await measure(app, "1988 WatchLaterQueue mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1988 WATCHLATERQUEUE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
