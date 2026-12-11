import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2087 RoundTimer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2087" } });
  await measure(app, "2087 RoundTimer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2087 ROUNDTIMER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
