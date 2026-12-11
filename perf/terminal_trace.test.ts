import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2557 TerminalTrace: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2557" } });
  await measure(app, "2557 TerminalTrace mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2557 TERMINALTRACE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
