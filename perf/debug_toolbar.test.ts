import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1262 DebugToolbar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1262" } });
  await measure(app, "1262 DebugToolbar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1262 DEBUGTOOLBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
