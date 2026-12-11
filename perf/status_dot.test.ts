import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0075 StatusDot: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0075" } });
  await measure(app, "0075 StatusDot mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0075 STATUSDOT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
