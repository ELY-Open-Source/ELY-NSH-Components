import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0514 CardFlipDetails: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0514" } });
  await measure(app, "0514 CardFlipDetails theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
