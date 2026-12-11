import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0572 SelfieLiveness: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0572" } });
  await measure(app, "0572 SelfieLiveness mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0572 SELFIELIVENESS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
