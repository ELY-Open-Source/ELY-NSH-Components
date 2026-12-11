import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1326 ChordGenerator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1326" } });
  await measure(app, "1326 ChordGenerator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1326 CHORDGENERATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
