import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1267 TerminalSplit: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1267" } });
  await measure(app, "1267 TerminalSplit theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
