import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2406 TerminalLoading: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2406" } });
  await measure(app, "2406 TerminalLoading mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2406 TERMINALLOADING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
