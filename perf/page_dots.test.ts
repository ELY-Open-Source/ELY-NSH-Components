import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0119 PageDots: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0119" } });
  await measure(app, "0119 PageDots theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
