import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2133 TeamSelect: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2133" } });
  await measure(app, "2133 TeamSelect theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
