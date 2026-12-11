import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1968 ReadingProgress: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1968" } });
  await measure(app, "1968 ReadingProgress mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1968 READINGPROGRESS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
