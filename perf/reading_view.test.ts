import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0938 ReadingView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0938" } });
  await measure(app, "0938 ReadingView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0938 READINGVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
