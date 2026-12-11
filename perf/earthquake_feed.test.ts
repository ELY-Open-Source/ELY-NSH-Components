import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2459 EarthquakeFeed: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2459" } });
  await measure(app, "2459 EarthquakeFeed mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2459 EARTHQUAKEFEED");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
