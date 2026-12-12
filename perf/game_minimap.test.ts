import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2076 GameMinimap: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2076" } });
  await measure(app, "2076 GameMinimap theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
