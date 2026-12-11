import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2441 CctvWall: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2441" } });
  await measure(app, "2441 CctvWall mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2441 CCTVWALL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
