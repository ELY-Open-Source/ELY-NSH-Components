import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0606 ArTryOnButton: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0606" } });
  await measure(app, "0606 ArTryOnButton theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
