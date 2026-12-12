import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0314 PadGrid: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0314" } });
  await measure(app, "0314 PadGrid theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
