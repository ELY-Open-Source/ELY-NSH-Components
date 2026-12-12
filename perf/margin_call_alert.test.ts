import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0440 MarginCallAlert: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0440" } });
  await measure(app, "0440 MarginCallAlert theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
