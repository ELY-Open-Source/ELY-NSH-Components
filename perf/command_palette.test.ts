import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0171 CommandPalette: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0171" } });
  await measure(app, "0171 CommandPalette mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0171 COMMANDPALETTE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
