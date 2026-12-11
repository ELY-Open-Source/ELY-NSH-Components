import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1745 SplitFare: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1745" } });
  await measure(app, "1745 SplitFare mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1745 SPLITFARE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
