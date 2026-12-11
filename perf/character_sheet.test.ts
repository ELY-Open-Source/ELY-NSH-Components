import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2117 CharacterSheet: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2117" } });
  await measure(app, "2117 CharacterSheet mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2117 CHARACTERSHEET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
