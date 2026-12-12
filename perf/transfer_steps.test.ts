import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1754 TransferSteps: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1754" } });
  await measure(app, "1754 TransferSteps theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
