import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0375 OptionChain: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0375" } });
  await measure(app, "0375 OptionChain theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
