import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2131 MatchmakingStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2131" } });
  await measure(app, "2131 MatchmakingStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2131 MATCHMAKINGSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
