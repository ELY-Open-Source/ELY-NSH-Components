import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0546 PosTerminalScreen: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "0546 PosTerminalScreen mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0546 POSTERMINALSCREEN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
