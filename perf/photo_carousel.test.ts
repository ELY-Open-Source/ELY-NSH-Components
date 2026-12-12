import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1813 PhotoCarousel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1813" } });
  await measure(app, "1813 PhotoCarousel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
