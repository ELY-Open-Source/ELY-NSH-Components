import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0296 InfiniteScroll: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0296" } });
  await measure(app, "0296 InfiniteScroll mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0296 INFINITESCROLL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
