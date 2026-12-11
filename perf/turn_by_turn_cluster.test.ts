import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1630 TurnByTurnCluster: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1630" } });
  await measure(app, "1630 TurnByTurnCluster mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1630 TURNBYTURNCLUSTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
