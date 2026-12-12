import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0565 AutoPaySetup: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0565" } });
  await measure(app, "0565 AutoPaySetup theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
