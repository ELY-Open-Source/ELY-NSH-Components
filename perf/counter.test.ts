import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0086 Counter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0086" } });
  await measure(app, "0086 Counter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0086 COUNTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
