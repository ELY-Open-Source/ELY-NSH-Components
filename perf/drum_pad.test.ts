import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0313 DrumPad: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0313" } });
  await measure(app, "0313 DrumPad mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0313 DRUMPAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
