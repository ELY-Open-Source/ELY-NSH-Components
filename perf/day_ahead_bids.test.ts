import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2357 DayAheadBids: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2357" } });
  await measure(app, "2357 DayAheadBids mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2357 DAYAHEADBIDS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
