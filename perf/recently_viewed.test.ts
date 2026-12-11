import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0603 RecentlyViewed: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0603" } });
  await measure(app, "0603 RecentlyViewed mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0603 RECENTLYVIEWED");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
