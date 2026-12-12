import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2238 AndonBoard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2238" } });
  await measure(app, "2238 AndonBoard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
