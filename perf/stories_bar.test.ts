import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1872 StoriesBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1872" } });
  await measure(app, "1872 StoriesBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1872 STORIESBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
