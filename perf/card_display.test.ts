import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0513 CardDisplay: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0513" } });
  await measure(app, "0513 CardDisplay theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
