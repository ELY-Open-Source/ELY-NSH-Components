import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1498 ProducerNotes: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1498" } });
  await measure(app, "1498 ProducerNotes mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1498 PRODUCERNOTES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
