import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2555 InterruptButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2555" } });
  await measure(app, "2555 InterruptButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2555 INTERRUPTBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
