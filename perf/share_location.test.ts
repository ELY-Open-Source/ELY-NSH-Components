import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1823 ShareLocation: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1823" } });
  await measure(app, "1823 ShareLocation theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
