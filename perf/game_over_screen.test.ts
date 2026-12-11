import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2105 GameOverScreen: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2105" } });
  await measure(app, "2105 GameOverScreen mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2105 GAMEOVERSCREEN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
