import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0339 ChordPad: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "0339 ChordPad mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0339 CHORDPAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
