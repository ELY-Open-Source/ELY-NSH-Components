import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2601 ArenaVote: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2601" } });
  await measure(app, "2601 ArenaVote mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2601 ARENAVOTE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
