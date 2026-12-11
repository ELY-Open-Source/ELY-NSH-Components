import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0480 CategoryBreakdown: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0480" } });
  await measure(app, "0480 CategoryBreakdown mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0480 CATEGORYBREAKDOWN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
