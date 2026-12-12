import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0723 BinLocationGrid: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0723" } });
  await measure(app, "0723 BinLocationGrid theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
