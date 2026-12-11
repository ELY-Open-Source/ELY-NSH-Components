import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1267 TerminalSplit: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1267" } });
  await measure(app, "1267 TerminalSplit mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1267 TERMINALSPLIT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
