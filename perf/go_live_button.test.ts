import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1482 GoLiveButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "1482 GoLiveButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1482 GOLIVEBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
