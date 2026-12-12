import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0519 CardControlsList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0519" } });
  await measure(app, "0519 CardControlsList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
