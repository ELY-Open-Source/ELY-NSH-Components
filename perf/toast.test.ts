import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0082 Toast: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0082" } });
  await measure(app, "0082 Toast mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0082 TOAST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
