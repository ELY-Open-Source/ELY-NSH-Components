import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0098 Stack: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0098" } });
  await measure(app, "0098 Stack mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0098 STACK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
