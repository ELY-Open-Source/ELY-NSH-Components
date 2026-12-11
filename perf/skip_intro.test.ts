import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1991 SkipIntro: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1991" } });
  await measure(app, "1991 SkipIntro mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1991 SKIPINTRO");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
