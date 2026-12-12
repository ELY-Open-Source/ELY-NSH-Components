import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0337 Metronome: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0337" } });
  await measure(app, "0337 Metronome theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
