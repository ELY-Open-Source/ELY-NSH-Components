import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1362 GraphicEq: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1362" } });
  await measure(app, "1362 GraphicEq theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
