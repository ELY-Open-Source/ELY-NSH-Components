import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0888 AudiogramChart: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0888" } });
  await measure(app, "0888 AudiogramChart theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
