import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2157 BattlePassTrack: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2157" } });
  await measure(app, "2157 BattlePassTrack mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2157 BATTLEPASSTRACK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
