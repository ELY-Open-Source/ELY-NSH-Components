import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2107 ConfirmQuit: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2107" } });
  await measure(app, "2107 ConfirmQuit theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
