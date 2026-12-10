import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2011 QueueUpNext: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "2011 QueueUpNext mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2011 QUEUEUPNEXT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
