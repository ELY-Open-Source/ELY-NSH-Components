import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1966 LiveBlog: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1966" } });
  await measure(app, "1966 LiveBlog theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
