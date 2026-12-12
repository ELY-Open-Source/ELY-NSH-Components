import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1361 ParametricEq: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1361" } });
  await measure(app, "1361 ParametricEq theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
