import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1922 CallTimer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1922" } });
  await measure(app, "1922 CallTimer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1922 CALLTIMER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
