import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1319 MacroKnobs: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1319" } });
  await measure(app, "1319 MacroKnobs mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1319 MACROKNOBS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
