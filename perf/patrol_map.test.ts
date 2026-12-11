import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2489 PatrolMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2489" } });
  await measure(app, "2489 PatrolMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2489 PATROLMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
