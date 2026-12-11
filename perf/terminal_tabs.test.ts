import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1266 TerminalTabs: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1266" } });
  await measure(app, "1266 TerminalTabs mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1266 TERMINALTABS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
