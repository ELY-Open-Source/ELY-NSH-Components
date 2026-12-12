import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0268 TerminalView: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0268" } });
  await measure(app, "0268 TerminalView theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
