import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1875 HashtagHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1875" } });
  await measure(app, "1875 HashtagHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1875 HASHTAGHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
