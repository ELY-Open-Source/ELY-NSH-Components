import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2106 VictoryScreen: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2106" } });
  await measure(app, "2106 VictoryScreen mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2106 VICTORYSCREEN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
